//! The numbers of a record carried through as text, from the file's units
//! into the metres CreaBIM writes (CreaBIM #169): a layer one foot thick
//! goes out as 0.3048 m, not as 1 m in a file that says metres.
//!
//! A length is known by where it stands: the thickness of a layer, the
//! sizes of a profile, the coordinates of a point. A measure that says
//! what it is (`IFCLENGTHMEASURE(10.)`, `IFCAREAMEASURE(100.)`) is
//! converted wherever it stands.

use crate::step_read::Value;

/// The size of the file's units in metres, square metres and cubic metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scales {
    pub length: f64,
    pub area: f64,
    pub volume: f64,
}

impl Scales {
    /// A file in metres: nothing to convert.
    pub const ONE: Scales = Scales {
        length: 1.0,
        area: 1.0,
        volume: 1.0,
    };

    fn is_one(&self) -> bool {
        *self == Scales::ONE
    }
}

#[derive(Clone, Copy)]
enum Dim {
    Length,
    Area,
    Volume,
}

impl Scales {
    fn of(&self, d: Dim) -> f64 {
        match d {
            Dim::Length => self.length,
            Dim::Area => self.area,
            Dim::Volume => self.volume,
        }
    }
}

/// The arguments of `class` that are lengths, areas or volumes (IFC4
/// order; IFC2X3 agrees on these).
fn dims(class: &str) -> &'static [(usize, Dim)] {
    use Dim::*;
    match class {
        "IFCCARTESIANPOINT" | "IFCCARTESIANPOINTLIST2D" | "IFCCARTESIANPOINTLIST3D" => {
            &[(0, Length)]
        }
        "IFCVECTOR" | "IFCCIRCLE" => &[(1, Length)],
        "IFCELLIPSE" => &[(1, Length), (2, Length)],
        "IFCMATERIALLAYER" => &[(1, Length)],
        "IFCMATERIALLAYERSETUSAGE" => &[(3, Length), (4, Length)],
        "IFCMATERIALPROFILESETUSAGE" | "IFCMATERIALPROFILESETUSAGETAPERING" => &[(2, Length)],
        "IFCRECTANGLEPROFILEDEF" | "IFCELLIPSEPROFILEDEF" => &[(3, Length), (4, Length)],
        "IFCROUNDEDRECTANGLEPROFILEDEF" => &[(3, Length), (4, Length), (5, Length)],
        "IFCRECTANGLEHOLLOWPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
        ],
        "IFCCIRCLEPROFILEDEF" => &[(3, Length)],
        "IFCCIRCLEHOLLOWPROFILEDEF" => &[(3, Length), (4, Length)],
        // depth, widths, thicknesses and radii; the slopes after are angles
        "IFCISHAPEPROFILEDEF" | "IFCUSHAPEPROFILEDEF" | "IFCZSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
        ],
        "IFCLSHAPEPROFILEDEF" | "IFCCSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
        ],
        "IFCTSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
            (9, Length),
        ],
        "IFCEXTRUDEDAREASOLID" | "IFCEXTRUDEDAREASOLIDTAPERED" => &[(3, Length)],
        "IFCBLOCK" | "IFCRECTANGULARPYRAMID" => &[(1, Length), (2, Length), (3, Length)],
        "IFCRIGHTCIRCULARCYLINDER" | "IFCRIGHTCIRCULARCONE" => &[(1, Length), (2, Length)],
        "IFCSPHERE" => &[(1, Length)],
        "IFCSWEPTDISKSOLID" => &[(1, Length), (2, Length)],
        "IFCPLANARBOX" | "IFCPLANAREXTENT" => &[(0, Length), (1, Length)],
        // lining depths, thicknesses and offsets; the transom and mullion
        // offsets of a window are ratios
        "IFCDOORLININGPROPERTIES" => &[
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
            (9, Length),
            (10, Length),
            (11, Length),
            (12, Length),
            (13, Length),
            (15, Length),
            (16, Length),
        ],
        "IFCDOORPANELPROPERTIES" => &[(4, Length)],
        "IFCWINDOWLININGPROPERTIES" => &[
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (13, Length),
            (14, Length),
            (15, Length),
        ],
        "IFCWINDOWPANELPROPERTIES" => &[(6, Length), (7, Length)],
        "IFCQUANTITYLENGTH" => &[(3, Length)],
        "IFCQUANTITYAREA" => &[(3, Area)],
        "IFCQUANTITYVOLUME" => &[(3, Volume)],
        _ => &[],
    }
}

/// What a measure named by its type is, if a length, area or volume.
fn typed(name: &str) -> Option<Dim> {
    match name {
        "IFCLENGTHMEASURE" | "IFCPOSITIVELENGTHMEASURE" | "IFCNONNEGATIVELENGTHMEASURE" => {
            Some(Dim::Length)
        }
        "IFCAREAMEASURE" => Some(Dim::Area),
        "IFCVOLUMEMEASURE" => Some(Dim::Volume),
        _ => None,
    }
}

/// Argument `i` of a `class` record, in metres.
pub fn arg(class: &str, i: usize, v: &Value, s: &Scales) -> Value {
    if s.is_one() {
        return v.clone();
    }
    match dims(class).iter().find(|(at, _)| *at == i) {
        Some((_, d)) => times(v, s.of(*d), s),
        None => value(v, s),
    }
}

/// A value in metres where it says it is a length, area or volume.
pub fn value(v: &Value, s: &Scales) -> Value {
    if s.is_one() {
        return v.clone();
    }
    match v {
        Value::Typed(t, inner) => match typed(t) {
            Some(d) => Value::Typed(t.clone(), Box::new(times(inner, s.of(d), s))),
            None => Value::Typed(t.clone(), Box::new(value(inner, s))),
        },
        Value::List(l) => Value::List(l.iter().map(|x| value(x, s)).collect()),
        other => other.clone(),
    }
}

/// Every number in `v` times `k`, at any depth of lists.
fn times(v: &Value, k: f64, s: &Scales) -> Value {
    match v {
        Value::Real(r) => Value::Real(r * k),
        Value::Int(i) => Value::Real(*i as f64 * k),
        Value::List(l) => Value::List(l.iter().map(|x| times(x, k, s)).collect()),
        other => value(other, s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEET: Scales = Scales {
        length: 0.3048,
        area: 0.09290304,
        volume: 0.028316846592,
    };

    #[test]
    fn a_point_and_a_layer_are_lengths_a_layer_set_name_is_not() {
        let p = Value::List(vec![Value::Real(10.0), Value::Int(0), Value::Real(-1.0)]);
        assert_eq!(
            arg("IFCCARTESIANPOINT", 0, &p, &FEET),
            Value::List(vec![
                Value::Real(3.048),
                Value::Real(0.0),
                Value::Real(-0.3048)
            ])
        );
        assert_eq!(
            arg("IFCMATERIALLAYER", 1, &Value::Real(1.0), &FEET),
            Value::Real(0.3048)
        );
        let name = Value::Str("BLK12".into());
        assert_eq!(arg("IFCMATERIALLAYERSET", 1, &name, &FEET), name);
    }

    #[test]
    fn a_measure_says_what_it_is_and_a_count_is_left_alone() {
        let area = Value::Typed("IFCAREAMEASURE".into(), Box::new(Value::Real(100.0)));
        match value(&area, &FEET) {
            Value::Typed(_, v) => assert!((v.as_f64().unwrap() - 9.290304).abs() < 1e-9),
            v => panic!("{v:?}"),
        }
        let count = Value::Typed("IFCCOUNTMEASURE".into(), Box::new(Value::Real(3.0)));
        assert_eq!(value(&count, &FEET), count);
    }

    #[test]
    fn a_window_mullion_offset_is_a_ratio() {
        assert_eq!(
            arg("IFCWINDOWLININGPROPERTIES", 10, &Value::Real(0.5), &FEET),
            Value::Real(0.5)
        );
    }
}
