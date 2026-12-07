//! The joints between like faces: where two faces of one material carry on
//! in one plane (a wall on the wall below, a slab against a slab), the edge
//! each element draws there is no edge of the whole. The model styles leave
//! those lines out.

use crate::SceneItem;
use glam::{DVec3, Vec3};
use std::collections::HashMap;

/// A triangle with its plane.
struct Tri {
    p: [DVec3; 3],
    n: DVec3,
    d: f64,
}

impl Tri {
    /// Is `q` (on its plane) inside it, edges included?
    fn holds(&self, q: DVec3) -> bool {
        let eps = 1e-6;
        let [a, b, c] = self.p;
        let s = |u: DVec3, v: DVec3| (v - u).cross(q - u).dot(self.n);
        s(a, b) >= -eps && s(b, c) >= -eps && s(c, a) >= -eps
    }

    fn on_plane(&self, q: DVec3, tol: f64) -> bool {
        (self.n.dot(q) - self.d).abs() < tol
    }
}

/// The scene's faces, by item and by where they are, to find joints.
pub struct FlushIndex {
    /// Each item's triangles, and a key that is the same for items of
    /// one material (colour and surface).
    items: Vec<(Vec<Tri>, [u32; 6])>,
    /// Triangles (item, triangle) by grid cell.
    grid: HashMap<(i32, i32, i32), Vec<(u32, u32)>>,
    /// Triangles too big for the grid, looked at every time.
    big: Vec<(u32, u32)>,
}

const CELL: f64 = 0.5;
const MAX_CELLS: i64 = 4096;

fn cell_of(p: DVec3) -> (i32, i32, i32) {
    (
        (p.x / CELL).floor() as i32,
        (p.y / CELL).floor() as i32,
        (p.z / CELL).floor() as i32,
    )
}

impl FlushIndex {
    pub fn new(scene: &[SceneItem]) -> Self {
        let mut items = Vec::with_capacity(scene.len());
        let mut grid: HashMap<(i32, i32, i32), Vec<(u32, u32)>> = HashMap::new();
        let mut big = Vec::new();
        for (k, s) in scene.iter().enumerate() {
            let key = [
                s.color[0].to_bits(),
                s.color[1].to_bits(),
                s.color[2].to_bits(),
                s.surface[0].to_bits(),
                s.surface[1].to_bits(),
                s.surface[2].to_bits(),
            ];
            let mut tris = Vec::new();
            if !s.ghost {
                for t in s.mesh.indices.chunks(3) {
                    if t.len() < 3 {
                        continue;
                    }
                    let p = |i: u32| Vec3::from(s.mesh.positions[i as usize]).as_dvec3();
                    let p = [p(t[0]), p(t[1]), p(t[2])];
                    let n = (p[1] - p[0]).cross(p[2] - p[0]);
                    if n.length() < 1e-12 {
                        continue;
                    }
                    let n = n.normalize();
                    let ti = tris.len() as u32;
                    let lo = p[0].min(p[1]).min(p[2]);
                    let hi = p[0].max(p[1]).max(p[2]);
                    let (a, b) = (cell_of(lo), cell_of(hi));
                    let count =
                        (b.0 - a.0 + 1) as i64 * (b.1 - a.1 + 1) as i64 * (b.2 - a.2 + 1) as i64;
                    if count > MAX_CELLS {
                        big.push((k as u32, ti));
                    } else {
                        for x in a.0..=b.0 {
                            for y in a.1..=b.1 {
                                for z in a.2..=b.2 {
                                    grid.entry((x, y, z)).or_default().push((k as u32, ti));
                                }
                            }
                        }
                    }
                    tris.push(Tri {
                        p,
                        n,
                        d: n.dot(p[0]),
                    });
                }
            }
            items.push((tris, key));
        }
        Self { items, grid, big }
    }

    /// Is the edge `a`–`b` of item `item` no line of the whole: along it,
    /// a face of the item carries on, in its plane, into a face of
    /// another item of the same material (a joint), or into another face
    /// of the item itself with nothing else meeting it there (a seam where
    /// the face was cut in pieces)?
    pub fn is_joint(&self, item: usize, a: DVec3, b: DVec3) -> bool {
        let Some((own, key)) = self.items.get(item) else {
            return false;
        };
        let along = b - a;
        if along.length() < 1e-6 {
            return false;
        }
        // the item's faces the edge runs along
        let m = (a + b) / 2.0;
        let faces: Vec<&Tri> = own
            .iter()
            .filter(|t| t.on_plane(a, 1e-4) && t.on_plane(b, 1e-4) && t.holds(m))
            .collect();
        let step = 0.01;
        faces.iter().any(|f| {
            // away from the face: the side its third corner is not on (a
            // test point inside it would miss a face thinner than `step`)
            let mut across = f.n.cross(along).normalize_or_zero();
            let inside = (f.p[0] + f.p[1] + f.p[2]) / 3.0;
            if (inside - a).dot(across) > 0.0 {
                across = -across;
            }
            // all along the edge, the plane carries on into a like face
            [0.2, 0.5, 0.8].iter().all(|t| {
                let p = a + along * *t;
                let q = p + across * step;
                // the item's own face carrying on
                let own_on = own
                    .iter()
                    .any(|o| o.n.dot(f.n) > 0.999 && o.on_plane(q, 2e-3) && o.holds(q));
                if own_on {
                    // a seam, unless another face of the item meets the
                    // plane here (then the edge is that corner)
                    return !own.iter().any(|o| {
                        o.n.dot(f.n) < 0.999
                            && o.on_plane(a, 1e-4)
                            && o.on_plane(b, 1e-4)
                            && o.holds(p)
                    });
                }
                self.near(q).any(|(k, ti)| {
                    let (tris, other) = &self.items[k as usize];
                    if k as usize == item || other != key {
                        return false;
                    }
                    let o = &tris[ti as usize];
                    o.n.dot(f.n) > 0.999 && o.on_plane(q, 2e-3) && o.holds(q)
                })
            })
        })
    }

    fn near(&self, q: DVec3) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.grid
            .get(&cell_of(q))
            .into_iter()
            .flatten()
            .chain(self.big.iter())
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::TriMesh;

    fn block(lo: [f32; 3], hi: [f32; 3], color: [f32; 3]) -> SceneItem {
        let (l, h) = (Vec3::from(lo).as_dvec3(), Vec3::from(hi).as_dvec3());
        let c = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
        let mut mesh = TriMesh::default();
        mesh.add_quad(
            [
                c(l.x, l.y, l.z),
                c(h.x, l.y, l.z),
                c(h.x, l.y, h.z),
                c(l.x, l.y, h.z),
            ],
            -DVec3::Y,
        );
        mesh.add_quad(
            [
                c(l.x, h.y, l.z),
                c(l.x, h.y, h.z),
                c(h.x, h.y, h.z),
                c(h.x, h.y, l.z),
            ],
            DVec3::Y,
        );
        mesh.add_quad(
            [
                c(l.x, l.y, l.z),
                c(l.x, l.y, h.z),
                c(l.x, h.y, h.z),
                c(l.x, h.y, l.z),
            ],
            -DVec3::X,
        );
        mesh.add_quad(
            [
                c(h.x, l.y, l.z),
                c(h.x, h.y, l.z),
                c(h.x, h.y, h.z),
                c(h.x, l.y, h.z),
            ],
            DVec3::X,
        );
        mesh.add_quad(
            [
                c(l.x, l.y, l.z),
                c(l.x, h.y, l.z),
                c(h.x, h.y, l.z),
                c(h.x, l.y, l.z),
            ],
            -DVec3::Z,
        );
        mesh.add_quad(
            [
                c(l.x, l.y, h.z),
                c(h.x, l.y, h.z),
                c(h.x, h.y, h.z),
                c(l.x, h.y, h.z),
            ],
            DVec3::Z,
        );
        SceneItem {
            id: creabim_core::ElementId::new(),
            mesh,
            color,
            surface: crate::scene::PLAIN_SURFACE,
            ghost: false,
            layer: None,
            finish: None,
        }
    }

    #[test]
    fn a_wall_on_a_like_wall_has_no_joint_but_a_different_one_has() {
        let white = [0.9, 0.9, 0.9];
        let low = block([0.0, 0.0, 0.0], [5.0, 0.3, 3.0], white);
        let high = block([0.0, 0.0, 3.0], [5.0, 0.3, 6.0], white);
        let other = block([0.0, 0.0, 3.0], [5.0, 0.3, 6.0], [0.5, 0.3, 0.2]);
        // the top front edge of the lower wall, on its outer face
        let (a, b) = (DVec3::new(0.0, 0.0, 3.0), DVec3::new(5.0, 0.0, 3.0));
        let like = FlushIndex::new(&[low.clone(), high]);
        assert!(like.is_joint(0, a, b));
        assert!(like.is_joint(1, a, b));
        let unlike = FlushIndex::new(&[low.clone(), other]);
        assert!(!unlike.is_joint(0, a, b));
        // the wall's own corner is no joint
        let alone = FlushIndex::new(&[low]);
        assert!(!alone.is_joint(0, DVec3::ZERO, DVec3::new(0.0, 0.0, 3.0)));
    }
    /// `item` with its front face (y = lo.y) made of `points` and
    /// `triangles` instead of two halves.
    fn front(mut item: SceneItem, points: &[DVec3], triangles: &[[usize; 3]]) -> SceneItem {
        // the front is the first quad `block` adds
        item.mesh.indices.drain(0..6);
        item.mesh.add_polygon(points, triangles, -DVec3::Y);
        item
    }

    #[test]
    fn a_joint_along_a_face_thinner_than_the_probe_is_found() {
        // CG-1: the lower wall's front ends at the top in a sliver (15 mm
        // at one end, nothing at the other) along the joint; the side of
        // the face was looked for 10 mm in, outside it, and the joint drawn
        let white = [0.9, 0.9, 0.9];
        let c = DVec3::new;
        let low = front(
            block([0.0, 0.0, 0.0], [5.0, 0.3, 3.0], white),
            &[
                c(0.0, 0.0, 0.0),
                c(5.0, 0.0, 0.0),
                c(5.0, 0.0, 2.985),
                c(0.0, 0.0, 2.985),
                c(0.0, 0.0, 3.0),
                c(5.0, 0.0, 3.0),
            ],
            &[[0, 1, 2], [0, 2, 3], [3, 2, 5], [3, 5, 4]],
        );
        let high = block([0.0, 0.0, 3.0], [5.0, 0.3, 6.0], white);
        let other = block([0.0, 0.0, 3.0], [5.0, 0.3, 6.0], [0.5, 0.3, 0.2]);
        let (a, b) = (c(0.0, 0.0, 3.0), c(5.0, 0.0, 3.0));
        assert!(FlushIndex::new(&[low.clone(), high]).is_joint(0, a, b));
        assert!(!FlushIndex::new(&[low.clone(), other]).is_joint(0, a, b));
        assert!(!FlushIndex::new(&[low]).is_joint(0, a, b));
    }

    #[test]
    fn a_seam_inside_one_face_is_no_line_but_a_corner_on_it_is() {
        // CG-1: the front cut in pieces that do not meet corner to corner
        // (the lower piece's top edge runs past the upper pieces' corner)
        let white = [0.9, 0.9, 0.9];
        let c = DVec3::new;
        let points = [
            c(0.0, 0.0, 0.0),
            c(5.0, 0.0, 0.0),
            c(5.0, 0.0, 2.7),
            c(0.0, 0.0, 2.7),
            c(2.5, 0.0, 2.7),
            c(2.5, 0.0, 3.0),
            c(0.0, 0.0, 3.0),
            c(5.0, 0.0, 3.0),
        ];
        let wall = front(
            block([0.0, 0.0, 0.0], [5.0, 0.3, 3.0], white),
            &points,
            &[
                [0, 1, 2],
                [0, 2, 3],
                [3, 4, 5],
                [3, 5, 6],
                [4, 2, 7],
                [4, 7, 5],
            ],
        );
        let (a, b) = (c(0.0, 0.0, 2.7), c(5.0, 0.0, 2.7));
        assert!(FlushIndex::new(std::slice::from_ref(&wall)).is_joint(0, a, b));
        // the same seam with a ledge of the wall meeting the face along it
        let mut ledged = wall.clone();
        let ledge = block([1.0, -0.2, 2.5], [4.0, 0.0, 2.7], white);
        ledged.mesh.append(&ledge.mesh);
        let (a, b) = (c(1.0, 0.0, 2.7), c(4.0, 0.0, 2.7));
        assert!(!FlushIndex::new(&[ledged]).is_joint(0, a, b));
        // the wall's own outline stays
        let index = FlushIndex::new(&[wall]);
        assert!(!index.is_joint(0, c(0.0, 0.0, 3.0), c(5.0, 0.0, 3.0)));
        assert!(!index.is_joint(0, c(0.0, 0.0, 0.0), c(0.0, 0.0, 3.0)));
    }
}
