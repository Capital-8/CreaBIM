//! What a save with no edits used to lose (CreaBIM #214, found by
//! round-trip test E04): a group that holds only an assembly, the
//! quantities of what comes in as a mesh and of a type, and a Status that
//! says more than one thing. And one it used to make up: a Status for what
//! the file gives none.

use creabim_core::{Document, ElementId, ElementKind, Model};
use creabim_ifc::{export_ifc4, import_ifc, ExportOptions};

/// Three blocks and a door type. The group (#70) is written before what
/// makes its assembly one (#73), as Bonsai does.
const FILE: &str = "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [DesignTransferView]'),'2;1');
FILE_NAME('rest.ifc','2026-12-28T00:00:00',(''),(''),'test','test','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('0aaaaaaaaaaaaaaaaaaa01',$,'Rest',$,$,$,$,(#11),#10);
#2=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#6=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);
#10=IFCUNITASSIGNMENT((#2,#6));
#11=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#14,$);
#12=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#11,$,.MODEL_VIEW.,$);
#13=IFCCARTESIANPOINT((0.,0.,0.));
#14=IFCAXIS2PLACEMENT3D(#13,$,$);
#20=IFCSITE('0aaaaaaaaaaaaaaaaaaa02',$,'Site',$,$,#21,$,$,.ELEMENT.,$,$,$,$,$);
#21=IFCLOCALPLACEMENT($,#14);
#22=IFCBUILDING('0aaaaaaaaaaaaaaaaaaa03',$,'Building',$,$,#23,$,$,.ELEMENT.,$,$,$);
#23=IFCLOCALPLACEMENT(#21,#14);
#24=IFCBUILDINGSTOREY('0aaaaaaaaaaaaaaaaaaa04',$,'Ground',$,$,#25,$,$,.ELEMENT.,0.);
#25=IFCLOCALPLACEMENT(#23,#14);
#26=IFCRELAGGREGATES('0aaaaaaaaaaaaaaaaaaa05',$,$,$,#1,(#20));
#27=IFCRELAGGREGATES('0aaaaaaaaaaaaaaaaaaa06',$,$,$,#20,(#22));
#28=IFCRELAGGREGATES('0aaaaaaaaaaaaaaaaaaa07',$,$,$,#22,(#24));
#30=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,2.,3.);
#31=IFCDIRECTION((0.,0.,1.));
#40=IFCBUILDINGELEMENTPROXY('0aaaaaaaaaaaaaaaaaaa10',$,'Coming down',$,$,#41,#42,$,$);
#41=IFCLOCALPLACEMENT(#25,#14);
#42=IFCPRODUCTDEFINITIONSHAPE($,$,(#43));
#43=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#44));
#44=IFCEXTRUDEDAREASOLID(#30,#14,#31,1.);
#45=IFCBUILDINGELEMENTPROXY('0aaaaaaaaaaaaaaaaaaa11',$,'Staying',$,$,#41,#46,$,$);
#46=IFCPRODUCTDEFINITIONSHAPE($,$,(#47));
#47=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#48));
#48=IFCEXTRUDEDAREASOLID(#30,#14,#31,1.);
#49=IFCBUILDINGELEMENTPROXY('0aaaaaaaaaaaaaaaaaaa12',$,'Quiet',$,$,#41,#50,$,$);
#50=IFCPRODUCTDEFINITIONSHAPE($,$,(#51));
#51=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#52));
#52=IFCEXTRUDEDAREASOLID(#30,#14,#31,1.);
#53=IFCRELCONTAINEDINSPATIALSTRUCTURE('0aaaaaaaaaaaaaaaaaaa13',$,$,$,(#40,#49),#24);
#54=IFCPROPERTYENUMERATEDVALUE('Status',$,(IFCLABEL('EXISTING'),IFCLABEL('DEMOLISH')),$);
#55=IFCPROPERTYSET('0aaaaaaaaaaaaaaaaaaa14',$,'EPset_Status',$,(#54));
#56=IFCRELDEFINESBYPROPERTIES('0aaaaaaaaaaaaaaaaaaa15',$,$,$,(#40),#55);
#57=IFCPROPERTYENUMERATEDVALUE('Status',$,(IFCLABEL('EXISTING')),$);
#58=IFCPROPERTYSET('0aaaaaaaaaaaaaaaaaaa16',$,'EPset_Status',$,(#57));
#59=IFCRELDEFINESBYPROPERTIES('0aaaaaaaaaaaaaaaaaaa17',$,$,$,(#45),#58);
#60=IFCQUANTITYAREA('Top',$,$,6.25,$);
#61=IFCELEMENTQUANTITY('0aaaaaaaaaaaaaaaaaaa18',$,'Qto_Block',$,$,(#60));
#62=IFCRELDEFINESBYPROPERTIES('0aaaaaaaaaaaaaaaaaaa19',$,$,$,(#40),#61);
#63=IFCELEMENTQUANTITY('0aaaaaaaaaaaaaaaaaaa20',$,'Qto_Empty',$,$,());
#64=IFCRELDEFINESBYPROPERTIES('0aaaaaaaaaaaaaaaaaaa21',$,$,$,(#45),#63);
#65=IFCQUANTITYLENGTH('Width',$,$,0.875,$);
#66=IFCELEMENTQUANTITY('0aaaaaaaaaaaaaaaaaaa22',$,'Qto_DoorBaseQuantities',$,$,(#65));
#67=IFCDOORTYPE('0aaaaaaaaaaaaaaaaaaa23',$,'D1',$,$,(#66),$,$,$,.DOOR.,.SINGLE_SWING_LEFT.,$,$);
#69=IFCGROUP('0aaaaaaaaaaaaaaaaaaa24',$,'Linked',$,$);
#70=IFCRELASSIGNSTOGROUP('0aaaaaaaaaaaaaaaaaaa25',$,$,$,(#71),$,#69);
#71=IFCELEMENTASSEMBLY('0aaaaaaaaaaaaaaaaaaa26',$,'Agg',$,$,#41,$,$,$,$);
#72=IFCRELCONTAINEDINSPATIALSTRUCTURE('0aaaaaaaaaaaaaaaaaaa27',$,$,$,(#71),#24);
#73=IFCRELAGGREGATES('0aaaaaaaaaaaaaaaaaaa28',$,$,$,#71,(#45));
ENDSEC;
END-ISO-10303-21;
";

fn save(m: &Model) -> String {
    export_ifc4(m, &ExportOptions::default())
}

/// The file opened and saved, then that opened and saved again.
fn saved_twice() -> [String; 2] {
    let once = save(&import_ifc(FILE).unwrap().model);
    let twice = save(&import_ifc(&once).unwrap().model);
    [once, twice]
}

/// The record numbered `n` (`#12`), from its class on.
fn record<'a>(ifc: &'a str, n: &str) -> &'a str {
    ifc.lines()
        .find_map(|l| l.strip_prefix(&format!("{n}=")))
        .unwrap_or_else(|| panic!("no {n}"))
}

/// The number and text of the one record holding `what`.
fn holding<'a>(ifc: &'a str, what: &str) -> (&'a str, &'a str) {
    let mut all = ifc.lines().filter(|l| l.contains(what));
    let one = all.next().unwrap_or_else(|| panic!("no {what}"));
    assert!(all.next().is_none(), "{what} is written twice");
    one.split_once('=').unwrap()
}

fn element(m: &Model, name: &str) -> ElementId {
    m.iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .id
}

fn count(s: &str, needle: &str) -> usize {
    s.matches(needle).count()
}

#[test]
fn a_group_of_an_assembly_alone_comes_back() {
    for ifc in saved_twice() {
        let (group, _) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa24'");
        let (assembly, _) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa26'");
        let (_, rel) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa25'");
        assert!(
            rel.ends_with(&format!(",({assembly}),$,{group});")),
            "{rel}"
        );
    }
}

#[test]
fn a_meshs_quantities_come_back_until_its_shape_changes() {
    for ifc in saved_twice() {
        let (set, text) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa18'");
        assert!(text.contains("'Qto_Block'"), "{text}");
        assert!(ifc.contains("IFCQUANTITYAREA('Top',$,$,6.25,$)"));
        let (block, _) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa10'");
        let (_, rel) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa19'");
        assert!(rel.ends_with(&format!(",({block}),{set});")), "{rel}");
        // an empty set, which IFC doesn't allow, stays out
        assert!(!ifc.contains("Qto_Empty"));
    }
    let edit = |change: &dyn Fn(&mut creabim_core::FreeMesh)| {
        let mut doc = Document::from_model(import_ifc(FILE).unwrap().model);
        let block = element(doc.model(), "Coming down");
        doc.edit(block, "Edit", |e| match &mut e.kind {
            ElementKind::FreeMesh(m) => change(m),
            k => panic!("not a mesh: {k:?}"),
        })
        .unwrap();
        save(doc.model())
    };
    assert!(
        edit(&|m| m.origin.x += 5.0).contains("'Qto_Block'"),
        "moved"
    );
    assert!(!edit(&|m| m.scale = 2.0).contains("'Qto_Block'"), "resized");
}

#[test]
fn a_types_quantities_come_back() {
    let first = import_ifc(FILE).unwrap().model;
    assert!(
        matches!(
            first.get(element(&first, "D1")).unwrap().kind,
            ElementKind::ElementType(_)
        ),
        "a type of CreaBIM's own"
    );
    for ifc in saved_twice() {
        let (set, _) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa22'");
        assert!(ifc.contains("IFCQUANTITYLENGTH('Width',$,$,0.875,$)"));
        let (_, ty) = holding(&ifc, "'0aaaaaaaaaaaaaaaaaaa23'");
        assert!(
            ty.contains(&format!("({set})"))
                || ty.contains(&format!("{set},"))
                || ty.contains(&format!(",{set})")),
            "{ty}"
        );
    }
}

#[test]
fn a_status_goes_back_as_the_file_said_it_and_none_is_made_up() {
    let both = "'Status',$,(IFCLABEL('EXISTING'),IFCLABEL('DEMOLISH'))";
    let stands = "'Status',$,(IFCLABEL('EXISTING'))";
    for ifc in saved_twice() {
        // the two the file gave, in their own sets, and no third
        assert_eq!(count(&ifc, "'Status'"), 2);
        for (guid, says) in [
            ("'0aaaaaaaaaaaaaaaaaaa14'", both),
            ("'0aaaaaaaaaaaaaaaaaaa16'", stands),
        ] {
            let (_, set) = holding(&ifc, guid);
            let prop = set.rsplit_once('(').unwrap().1.trim_end_matches(");");
            let prop = prop.trim_end_matches(')');
            assert!(record(&ifc, prop).contains(says), "{set}");
        }
    }
    // marked here, the quiet one says so; the others are as they were
    let mut doc = Document::from_model(import_ifc(FILE).unwrap().model);
    let quiet = element(doc.model(), "Quiet");
    let down = creabim_core::phases::list(doc.model())
        .iter()
        .find(|p| p.demolition)
        .map(|p| p.id);
    assert!(down.is_some());
    doc.edit(quiet, "Phase", |e| e.phase.gone = down).unwrap();
    let ifc = save(doc.model());
    assert_eq!(count(&ifc, "'Status'"), 3);
    assert_eq!(count(&ifc, "'Status',$,(IFCLABEL('DEMOLISH'))"), 1);
    assert_eq!(count(&ifc, both), 1);
}
