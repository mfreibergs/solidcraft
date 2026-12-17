//! Body-qualified handles for an actual owning-face query.

use super::{
    invalid, Brep, BrepId, ClassGeometry, Curve, EntityRef, FaceId, FilletBody, FilletObject,
    InsertionBody, InsertionGeometry, ObjectRef, Point3, Result, Surface, Volume,
};
use crate::intersect::curve_class::{p5::ClassGeometryMut, CurveClassification};
use crate::query::face::p2::{
    curve_on_classify_mut, CurveOnClassifyBrep, CurveOnClassifyObjects, FaceBrep,
};
use crate::topology::{EdgeId, EdgeuseId, LoopId, VertexId, VertexuseId};

struct FaceObjects<'view, 'bodies> {
    geometry: &'view InsertionGeometry<'bodies>,
    role: InsertionBody,
}
impl ClassGeometry<FilletObject> for FaceObjects<'_, '_> {
    fn curve(&self, object: FilletObject) -> Option<&Curve> {
        self.geometry.curve(object)
    }
    fn surface(&self, object: FilletObject) -> Option<&Surface> {
        self.geometry.surface(object)
    }
    fn volume(&self, object: FilletObject) -> Option<&Volume> {
        self.geometry.volume(object)
    }
    fn point(&self, object: FilletObject) -> Option<Point3> {
        self.geometry.point(object)
    }
    fn classification_vertex_point(&self, object: FilletObject) -> Option<Point3> {
        self.geometry.classification_vertex_point(object)
    }
    fn topology_zone_tol_3d(&self, object: FilletObject) -> Option<f64> {
        self.geometry.topology_zone_tol_3d(object)
    }
    fn vertex_face_gap(
        &self,
        vertex: FilletObject,
        surface: &Surface,
        face: Option<FilletObject>,
    ) -> Option<f64> {
        self.geometry.vertex_face_gap(vertex, surface, face)
    }
    fn topology_entity(&self, object: FilletObject) -> Option<(&Brep, EntityRef)> {
        self.geometry.topology_entity(object)
    }
    fn topology_handle(&self, entity: EntityRef) -> Option<FilletObject> {
        Some(InsertionGeometry::handle(self.role, entity))
    }
    fn topology_handle_in(&self, brep: &Brep, entity: EntityRef) -> Option<FilletObject> {
        self.geometry.topology_handle_in(brep, entity)
    }
    fn topology_intersector_mate(
        &self,
        ti: FilletObject,
        entity: FilletObject,
    ) -> Option<Option<FilletObject>> {
        self.geometry.topology_intersector_mate(ti, entity)
    }
    fn brep_id(&self, brep: &Brep) -> Option<BrepId> {
        self.geometry.brep_id(brep)
    }
    fn owner_entity(&self, owner: ObjectRef) -> Option<(&Brep, EntityRef)> {
        self.geometry.owner_entity(owner)
    }
    fn owner_of(&self, owner: ObjectRef) -> Option<ObjectRef> {
        self.geometry.owner_of(owner)
    }
}
impl CurveOnClassifyObjects<FilletObject> for FaceObjects<'_, '_> {
    fn face(&self, id: FaceId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Face(id))
    }
    fn vertex(&self, id: VertexId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Vertex(id))
    }
    fn edge(&self, id: EdgeId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Edge(id))
    }
    fn vertexuse(&self, id: VertexuseId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Vertexuse(id))
    }
    fn edgeuse(&self, id: EdgeuseId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Edgeuse(id))
    }
    fn edge_curve(&self, id: EdgeId) -> FilletObject {
        match self.role {
            InsertionBody::Target => FilletObject::Curve(FilletBody::Target, id),
            InsertionBody::Pseudo => FilletObject::Curve(FilletBody::Pseudo, id),
            InsertionBody::Intermediate => FilletObject::IntermediateCurve(id),
        }
    }
    fn trim_curve(&self, id: EdgeuseId) -> FilletObject {
        match self.role {
            InsertionBody::Target => FilletObject::UvCurve(FilletBody::Target, id),
            InsertionBody::Pseudo => FilletObject::UvCurve(FilletBody::Pseudo, id),
            InsertionBody::Intermediate => FilletObject::IntermediateUvCurve(id),
        }
    }
    fn face_surface(&self, id: FaceId) -> Option<FilletObject> {
        self.geometry
            .body(self.role)
            .face(id)
            .ok()?
            .surface
            .as_ref()?;
        Some(FilletObject::FaceSurface(self.role, id))
    }
    fn loop_id(&self, object: FilletObject) -> Option<LoopId> {
        let (role, EntityRef::Loop(id)) = InsertionGeometry::topology(object)? else {
            return None;
        };
        (role == self.role).then_some(id)
    }
}

struct FaceObjectsMut<'view, 'bodies> {
    geometry: &'view mut InsertionGeometry<'bodies>,
    role: InsertionBody,
}
impl ClassGeometry<FilletObject> for FaceObjectsMut<'_, '_> {
    fn curve(&self, object: FilletObject) -> Option<&Curve> {
        self.geometry.curve(object)
    }
    fn surface(&self, object: FilletObject) -> Option<&Surface> {
        self.geometry.surface(object)
    }
    fn volume(&self, object: FilletObject) -> Option<&Volume> {
        self.geometry.volume(object)
    }
    fn point(&self, object: FilletObject) -> Option<Point3> {
        self.geometry.point(object)
    }
    fn classification_vertex_point(&self, object: FilletObject) -> Option<Point3> {
        self.geometry.classification_vertex_point(object)
    }
    fn topology_zone_tol_3d(&self, object: FilletObject) -> Option<f64> {
        self.geometry.topology_zone_tol_3d(object)
    }
    fn vertex_face_gap(
        &self,
        vertex: FilletObject,
        surface: &Surface,
        face: Option<FilletObject>,
    ) -> Option<f64> {
        self.geometry.vertex_face_gap(vertex, surface, face)
    }
    fn topology_entity(&self, object: FilletObject) -> Option<(&Brep, EntityRef)> {
        self.geometry.topology_entity(object)
    }
    fn topology_handle(&self, entity: EntityRef) -> Option<FilletObject> {
        Some(InsertionGeometry::handle(self.role, entity))
    }
    fn topology_handle_in(&self, brep: &Brep, entity: EntityRef) -> Option<FilletObject> {
        self.geometry.topology_handle_in(brep, entity)
    }
    fn topology_intersector_mate(
        &self,
        ti: FilletObject,
        entity: FilletObject,
    ) -> Option<Option<FilletObject>> {
        self.geometry.topology_intersector_mate(ti, entity)
    }
    fn brep_id(&self, brep: &Brep) -> Option<BrepId> {
        self.geometry.brep_id(brep)
    }
    fn owner_entity(&self, owner: ObjectRef) -> Option<(&Brep, EntityRef)> {
        self.geometry.owner_entity(owner)
    }
    fn owner_of(&self, owner: ObjectRef) -> Option<ObjectRef> {
        self.geometry.owner_of(owner)
    }
}
impl ClassGeometryMut<FilletObject> for FaceObjectsMut<'_, '_> {
    fn curve_mut(&mut self, _o: FilletObject) -> Option<&mut Curve> {
        None
    }
    fn topology_entity_mut(&mut self, object: FilletObject) -> Option<(&mut Brep, EntityRef)> {
        let (role, entity) = InsertionGeometry::topology(object)?;
        if role != self.role {
            return None;
        }
        Some((self.geometry.body_mut(role), entity))
    }
}
impl FaceBrep for FaceObjectsMut<'_, '_> {
    fn brep(&self) -> &Brep {
        self.geometry.body(self.role)
    }
}
impl CurveOnClassifyObjects<FilletObject> for FaceObjectsMut<'_, '_> {
    fn face(&self, id: FaceId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Face(id))
    }
    fn vertex(&self, id: VertexId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Vertex(id))
    }
    fn edge(&self, id: EdgeId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Edge(id))
    }
    fn vertexuse(&self, id: VertexuseId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Vertexuse(id))
    }
    fn edgeuse(&self, id: EdgeuseId) -> FilletObject {
        InsertionGeometry::handle(self.role, EntityRef::Edgeuse(id))
    }
    fn edge_curve(&self, id: EdgeId) -> FilletObject {
        match self.role {
            InsertionBody::Target => FilletObject::Curve(FilletBody::Target, id),
            InsertionBody::Pseudo => FilletObject::Curve(FilletBody::Pseudo, id),
            InsertionBody::Intermediate => FilletObject::IntermediateCurve(id),
        }
    }
    fn trim_curve(&self, id: EdgeuseId) -> FilletObject {
        match self.role {
            InsertionBody::Target => FilletObject::UvCurve(FilletBody::Target, id),
            InsertionBody::Pseudo => FilletObject::UvCurve(FilletBody::Pseudo, id),
            InsertionBody::Intermediate => FilletObject::IntermediateUvCurve(id),
        }
    }
    fn face_surface(&self, id: FaceId) -> Option<FilletObject> {
        self.geometry
            .body(self.role)
            .face(id)
            .ok()?
            .surface
            .as_ref()?;
        Some(FilletObject::FaceSurface(self.role, id))
    }
    fn loop_id(&self, object: FilletObject) -> Option<LoopId> {
        let (role, EntityRef::Loop(id)) = InsertionGeometry::topology(object)? else {
            return None;
        };
        (role == self.role).then_some(id)
    }
}
impl CurveOnClassifyBrep<FilletObject> for FaceObjectsMut<'_, '_> {
    fn brep_mut(&mut self) -> &mut Brep {
        self.geometry.body_mut(self.role)
    }
}

pub(super) fn classify(
    geometry: &mut InsertionGeometry<'_>,
    k: &crate::Kernel,
    face: FilletObject,
    do_point_classify: bool,
    cc: &mut CurveClassification<FilletObject>,
) -> Result<bool> {
    let (role, EntityRef::Face(face)) =
        InsertionGeometry::topology(face).ok_or_else(|| invalid("unknown Face role"))?
    else {
        return Err(invalid("handle is not a Face"));
    };
    geometry.body(role).face(face)?;
    let mut objects = FaceObjectsMut { geometry, role };
    let modified = curve_on_classify_mut(
        k,
        face,
        &mut objects,
        do_point_classify,
        cc,
        false,
        false,
        true,
    )?;
    if role == InsertionBody::Target && cc.doing_fillets() {
        resolve_rail_span(geometry, k, face, cc)?;
    }
    Ok(modified)
}

/// A short rail between two seams can pass through the combined
/// search band of a vertex without touching its ball. In that case
/// the face query can split the rail at the closest point and label
/// one or both intervals coincident with the exit seam. The Join and the rollover
/// already solved a contact on each seam. Use them only when the two
/// live edges on this face still agree with those solutions and the
/// whole rail is proved clear of the vertex.
fn resolve_rail_span(
    geometry: &InsertionGeometry<'_>,
    k: &crate::Kernel,
    face: FaceId,
    cc: &mut CurveClassification<FilletObject>,
) -> Result<()> {
    use crate::blend::fillet_geom::p1::FilletEdgeType;
    use crate::geom::tol::ScaledZero;
    use crate::intersect::point_class::PointClassType as Pc;
    use crate::topology::{edge, edgeuse::p1 as eu, vertex};

    let (Some(FilletObject::Curve(FilletBody::Pseudo, rail)), [a, b]) =
        (cc.curve(), cc.intervals())
    else {
        return Ok(());
    };
    let Some(FilletObject::Topology(FilletBody::Target, EntityRef::Vertex(grid))) = a.end.object()
    else {
        return Ok(());
    };
    if a.end.object() != b.start.object()
        || a.end.point_class() != Pc::Vertex
        || b.start.point_class() != Pc::Vertex
    {
        return Ok(());
    }
    let pseudo = &geometry.pseudo;
    let target = &geometry.target;
    let fe = pseudo.fillet_edge(rail)?;
    if fe.fillet_edge_type() != FilletEdgeType::Rail || fe.original_face() != Some(face) {
        return Ok(());
    }
    let (Some(start), Some(end)) = edge::start_end_vertices(pseudo.brep(), rail)? else {
        return Ok(());
    };
    // A shallow rail can be classified on the exit seam on *both*
    // sides of the vertex. Orient by the solved Join (edge use) and
    // rollover split (edge), independent of the tentative intervals.
    let first = pseudo.fillet_vertex(start)?;
    let last = pseudo.fillet_vertex(end)?;
    let (contact, side, exit, reverse) =
        match (first.point_class_object(), last.point_class_object()) {
            (Some(EntityRef::Edgeuse(side)), Some(EntityRef::Edge(exit))) => {
                (first, side, exit, false)
            }
            (Some(EntityRef::Edge(exit)), Some(EntityRef::Edgeuse(side))) => {
                (last, side, exit, true)
            }
            _ => return Ok(()),
        };
    let (near, across, along, far) = if reverse {
        (b.end, b.mid, a.mid, a.start)
    } else {
        (a.start, a.mid, b.mid, b.end)
    };
    let on_exit = FilletObject::Topology(FilletBody::Target, EntityRef::Edge(exit));
    if along.point_class() != Pc::Edge
        || along.object() != Some(on_exit)
        || far.object() != Some(on_exit)
        || !far.are_parameters_set()
    {
        return Ok(());
    }
    let Some(entry) = eu::edge(target, side)? else {
        return Ok(());
    };
    let on_entry = FilletObject::Topology(FilletBody::Target, EntityRef::Edge(entry));
    if entry == exit || !contact.point_classification().are_parameters_set() {
        return Ok(());
    }
    let agrees = match across.point_class() {
        Pc::Unknown | Pc::Face => near.object().is_none_or(|o| o == on_entry),
        Pc::Edge => across.object() == Some(on_exit) && near.object() == Some(on_exit),
        _ => false,
    };
    if !agrees {
        return Ok(());
    }
    let sides = vertex::edges(target, grid, Some(face))?;
    if sides.len() != 2 || !sides.contains(&entry) || !sides.contains(&exit) {
        return Ok(());
    }
    let Some(curve) = edge::curve(pseudo.brep(), rail)? else {
        return Ok(());
    };
    let zone = vertex::tolerance(target, grid)?;
    let corner = vertex::point(target, grid)?;
    let mut span = *a;
    span.set_interval(&cc.interval());
    span.end = b.end;
    let t = contact.original_t_param();
    let first = if reverse {
        &mut span.end
    } else {
        &mut span.start
    };
    first.set_class_object(Pc::Edge, Some(on_entry));
    first.set_t_param(t, false);
    let ends = if reverse {
        [exit, entry]
    } else {
        [entry, exit]
    };
    for ((edge_id, pc), param) in ends
        .into_iter()
        .zip([&mut span.start, &mut span.end])
        .zip([span.interval.min(), span.interval.max()])
    {
        let domain = edge::interval(target, edge_id)?;
        if !(domain.min() < pc.t_param() && pc.t_param() < domain.max()) {
            return Ok(());
        }
        let Some(seam) = edge::evaluation_curve(target, edge_id)? else {
            return Ok(());
        };
        let on_seam = seam.evaluate_point(k, pc.t_param())?;
        let gap = curve.evaluate_point(k, param)?.distance(on_seam);
        if !gap.is_finite() || gap > on_seam.scaled_zero() || on_seam.distance(corner) <= zone {
            return Ok(());
        }
        pc.set_gap_3d(gap);
        pc.set_sss_point(on_seam);
    }
    if !super::super::super::tangent_rollover::clears_vertex(k, curve, corner, zone)? {
        return Ok(());
    }
    span.mid.set_class_object(
        Pc::Face,
        Some(FilletObject::Topology(
            FilletBody::Target,
            EntityRef::Face(face),
        )),
    );
    cc.remove_at(1)?;
    *cc.at_mut(0)? = span;
    Ok(())
}

/// Legacy const query entry; owning native paths call `classify` instead.
pub(super) fn classify_readonly(
    geometry: &InsertionGeometry<'_>,
    k: &crate::Kernel,
    face: FilletObject,
    do_point_classify: bool,
    cc: &mut CurveClassification<FilletObject>,
) -> Result<bool> {
    let (role, EntityRef::Face(face)) =
        InsertionGeometry::topology(face).ok_or_else(|| invalid("unknown Face role"))?
    else {
        return Err(invalid("handle is not a Face"));
    };
    geometry.body(role).face(face)?;
    let objects = FaceObjects { geometry, role };
    crate::query::face::p2::curve_on_classify(
        k,
        geometry.body(role),
        face,
        &objects,
        do_point_classify,
        cc,
        false,
        false,
        true,
    )
}
