//! What a file in feet carries through goes back out in metres, as the
//! rest of the export does (CreaBIM #169, found by round-trip test R01):
//! a layer one foot thick is 0.3048 m, not 1 m.

use creabim_ifc::step_read::{parse, StepFile, Value};
use creabim_ifc::{export_ifc4, import_ifc, ExportOptions};

/// Two blocks in a project in feet and square feet. The first has a
/// 500 × 600 mm profile written in feet, and a property set with a length
/// of 10 ft and an area of 100 sq ft. The second uses a layer set one foot
/// thick, set half a foot down. (The type's own layer set is not kept
/// yet at all, in any unit: that is CreaBIM #171.)
const FEET: &str = "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [DesignTransferView]'),'2;1');
FILE_NAME('feet.ifc','2026-12-11T00:00:00',(''),(''),'test','test','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('0YvctVUKr0kugbFTf53O9L',$,'Feet',$,$,$,$,(#11),#10);
#2=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#3=IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);
#4=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.3048),#2);
#5=IFCCONVERSIONBASEDUNIT(#3,.LENGTHUNIT.,'FOOT',#4);
#6=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);
#7=IFCDIMENSIONALEXPONENTS(2,0,0,0,0,0,0);
#8=IFCMEASUREWITHUNIT(IFCAREAMEASURE(0.09290304),#6);
#9=IFCCONVERSIONBASEDUNIT(#7,.AREAUNIT.,'SQUARE FOOT',#8);
#10=IFCUNITASSIGNMENT((#5,#9));
#11=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#14,$);
#12=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#11,$,.MODEL_VIEW.,$);
#13=IFCCARTESIANPOINT((0.,0.,0.));
#14=IFCAXIS2PLACEMENT3D(#13,$,$);
#20=IFCSITE('2Lk4yZ1d58AwhZMGh9ZXDp',$,'Site',$,$,#21,$,$,.ELEMENT.,$,$,$,$,$);
#21=IFCLOCALPLACEMENT($,#14);
#22=IFCBUILDING('1Jd7nrbAz1sQvN3ofJ7yF8',$,'Building',$,$,#23,$,$,.ELEMENT.,$,$,$);
#23=IFCLOCALPLACEMENT(#21,#14);
#24=IFCBUILDINGSTOREY('3Vq6kNhUL0pP3iRkWnZK0x',$,'Ground',$,$,#25,$,$,.ELEMENT.,0.);
#25=IFCLOCALPLACEMENT(#23,#14);
#26=IFCRELAGGREGATES('0m5h9p6Bf4MAmIr6rXqFAj',$,$,$,#1,(#20));
#27=IFCRELAGGREGATES('2c8uXJ1u15Ix8wDZWbxIym',$,$,$,#20,(#22));
#28=IFCRELAGGREGATES('1fVbQ3zXr0Ae3u0pGvKgxQ',$,$,$,#22,(#24));
#30=IFCMATERIAL('Timber',$,$);
#31=IFCMATERIALLAYER(#30,1.,$,'Core',$,$,$);
#32=IFCMATERIALLAYERSET((#31),'BLK12',$);
#33=IFCBUILDINGELEMENTPROXYTYPE('1Akbal7tP5DAPW0ti$Qp30',$,'BLK',$,$,$,$,$,$,.NOTDEFINED.);
#34=IFCRELASSOCIATESMATERIAL('3mQx9oV4L6oOgqXk4m1Uu2',$,$,$,(#33),#32);
#35=IFCRECTANGLEPROFILEDEF(.AREA.,'500x600',$,1.6404199475,1.968503937);
#36=IFCMATERIALPROFILE('P',$,#30,#35,$,$);
#37=IFCMATERIALPROFILESET('PS',$,(#36),$);
#38=IFCMATERIALPROFILESETUSAGE(#37,$,$);
#40=IFCBUILDINGELEMENTPROXY('1CQ$T6FiLE9xsaQ2Dx2ReR',$,'Block',$,$,#41,#50,$,$);
#41=IFCLOCALPLACEMENT(#25,#14);
#42=IFCRELASSOCIATESMATERIAL('0EgfpBVZz7UecHCk08oEb3',$,$,$,(#40),#38);
#43=IFCRELDEFINESBYTYPE('2Yz0J4bZr9XQ0wq5eHcV3k',$,$,$,(#40),#33);
#44=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Hk3mQ7d9AxB2mV5Gf1d0e',$,$,$,(#40),#24);
#45=IFCPROPERTYSINGLEVALUE('Reach',$,IFCLENGTHMEASURE(10.),$);
#46=IFCPROPERTYSINGLEVALUE('Cover',$,IFCAREAMEASURE(100.),$);
#47=IFCPROPERTYSET('3K4yPj_vPFTBk6UiWESL3c',$,'Pset_Test',$,(#45,#46));
#48=IFCRELDEFINESBYPROPERTIES('1x2y3z4A5B6C7D8E9F0G1H',$,$,$,(#40),#47);
#50=IFCPRODUCTDEFINITIONSHAPE($,$,(#51));
#51=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#55));
#54=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,10.,10.);
#55=IFCEXTRUDEDAREASOLID(#54,#14,#56,1.);
#56=IFCDIRECTION((0.,0.,1.));
#60=IFCBUILDINGELEMENTPROXY('2tz_qGoTnE39xRyZ4ZqKhJ',$,'Panel',$,$,#61,#62,$,$);
#61=IFCLOCALPLACEMENT(#25,#14);
#62=IFCPRODUCTDEFINITIONSHAPE($,$,(#63));
#63=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#64));
#64=IFCEXTRUDEDAREASOLID(#54,#14,#56,1.);
#65=IFCMATERIALLAYERSETUSAGE(#32,.AXIS3.,.POSITIVE.,-0.5,$);
#66=IFCRELASSOCIATESMATERIAL('1x2y3z4A5B6C7D8E9F0G2H',$,$,$,(#60),#65);
#67=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Hk3mQ7d9AxB2mV5Gf1d0f',$,$,$,(#60),#24);
ENDSEC;
END-ISO-10303-21;
";

fn out() -> StepFile {
    let r = import_ifc(FEET).unwrap();
    parse(&export_ifc4(&r.model, &ExportOptions::default())).unwrap()
}

fn real(v: &Value) -> f64 {
    v.as_f64()
        .unwrap_or_else(|| panic!("not a number: {v:?}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The one record of `class` named `name` at argument `at`.
fn named<'a>(f: &'a StepFile, class: &str, at: usize, name: &str) -> &'a creabim_ifc::step_read::Entity {
    f.entities
        .values()
        .find(|e| e.is(class) && e.arg(at).as_str() == Some(name))
        .unwrap_or_else(|| panic!("no {class} {name}"))
}

#[test]
fn a_layer_one_foot_thick_goes_out_as_0_3048_m() {
    let f = out();
    let layer = named(&f, "IFCMATERIALLAYER", 3, "Core");
    let t = real(layer.arg(1));
    assert!(near(t, 0.3048), "layer thickness {t}");
    // and the usage set half a foot down is set 0.1524 m down
    let usage = f
        .entities
        .values()
        .find(|e| e.is("IFCMATERIALLAYERSETUSAGE"))
        .expect("the layer set usage goes out");
    let o = real(usage.arg(3));
    assert!(near(o, -0.1524), "offset {o}");
}

#[test]
fn a_profile_written_in_feet_goes_out_as_500_by_600_mm() {
    let f = out();
    let p = named(&f, "IFCRECTANGLEPROFILEDEF", 1, "500x600");
    let (x, y) = (real(p.arg(3)), real(p.arg(4)));
    assert!(near(x, 0.5) && near(y, 0.6), "{x} x {y}");
}

#[test]
fn a_kept_length_and_area_go_out_in_metres_and_square_metres() {
    let f = out();
    let value = |name: &str| named(&f, "IFCPROPERTYSINGLEVALUE", 0, name).arg(2).clone();
    match value("Reach") {
        Value::Typed(t, v) if t == "IFCLENGTHMEASURE" => {
            assert!(near(real(&v), 3.048), "reach {v:?}")
        }
        v => panic!("reach {v:?}"),
    }
    match value("Cover") {
        Value::Typed(t, v) if t == "IFCAREAMEASURE" => {
            assert!(near(real(&v), 9.290304), "cover {v:?}")
        }
        v => panic!("cover {v:?}"),
    }
}

#[test]
fn the_file_written_says_metres() {
    let f = out();
    let lengths: Vec<_> = f
        .entities
        .values()
        .filter(|e| e.arg(1).as_enum() == Some("LENGTHUNIT"))
        .map(|e| e.class.clone())
        .collect();
    assert_eq!(lengths, vec!["IFCSIUNIT".to_string()], "one length unit, the metre");
}
