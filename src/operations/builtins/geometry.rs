//! The builtin functions of geometry whose result only depends on their arguments: distances,
//! bounces, overlaps, polygons and rays.

use crate::bytecodes::BuiltinFunctionBytecode;
use crate::constants::errors;
use crate::constants::geometry::shapes::{POINT_STRUCT_NAME, RAY_HIT_STRUCT_NAME, RECT_STRUCT_NAME};
use crate::operations::builtins::functions::{arg, extract_f64, extract_u64, float_args};
use crate::results::{Element, OperationResult, Signal};
use crate::values::{StructValue, Text, Value};

/// Most cells `RaycastTilemap` and `HasLineOfSight` go through.
const MAX_RAY_CELLS: usize = 100_000;

fn float(v: f64) -> Value {
    Value::Float(Some(v))
}

/// An instance of the builtin structure `name`, its attributes in declaration order.
pub fn instance(name: &str, fields: &[(&str, Value)]) -> Value {
    let fields = fields.iter().map(|(field, value)| (Text::from(*field), value.clone())).collect();
    Value::Struct(Box::new(StructValue { name: name.into(), fields: Some(fields) }))
}

pub fn point(x: f64, y: f64) -> Value {
    instance(POINT_STRUCT_NAME, &[("x", float(x)), ("y", float(y))])
}

/// Where a ray stopped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub point: (f64, f64),
    pub normal: (f64, f64),
    pub distance: f64,
    pub index: u64,
}

impl Hit {
    fn value(self) -> Value {
        instance(
            RAY_HIT_STRUCT_NAME,
            &[
                ("x", float(self.point.0)),
                ("y", float(self.point.1)),
                ("normal_x", float(self.normal.0)),
                ("normal_y", float(self.normal.1)),
                ("distance", float(self.distance)),
                ("index", Value::UnsignedInteger(Some(self.index))),
            ],
        )
    }
}

fn null_struct(name: &str) -> Value {
    Value::Struct(Box::new(StructValue { name: name.into(), fields: None }))
}

/// The numbers of a `list<float>` argument.
pub fn float_list(el: &Element, what: &str, func_name: &str) -> Result<Vec<f64>, Signal> {
    let Value::List(list) = &el.value else {
        return Err(Signal::error(errors::ARGUMENT_ERROR, format!("`{what}` of `APICA::{func_name}` must be a list")));
    };
    let items = list.items.as_ref().ok_or_else(Signal::not_nullable_operation_error)?;
    items.iter().map(|item| extract_f64(&Element::init(item.clone()), func_name)).collect()
}

/// The integers of a `list<int>` argument.
pub fn int_list(el: &Element, what: &str, func_name: &str) -> Result<Vec<i64>, Signal> {
    let Value::List(list) = &el.value else {
        return Err(Signal::error(errors::ARGUMENT_ERROR, format!("`{what}` of `APICA::{func_name}` must be a list")));
    };
    let items = list.items.as_ref().ok_or_else(Signal::not_nullable_operation_error)?;
    items
        .iter()
        .map(|item| match item {
            Value::Integer(Some(i)) => Ok(*i),
            Value::UnsignedInteger(Some(u)) => Ok(i64::try_from(*u).unwrap_or(i64::MAX)),
            _ => Err(Signal::error(errors::ARGUMENT_ERROR, format!("`{what}` of `APICA::{func_name}` holds a non-integer"))),
        })
        .collect()
}

/// The points `x1, y1, x2, y2…` of a polygon, at least three.
fn polygon(el: &Element, what: &str, func_name: &str) -> Result<Vec<(f64, f64)>, Signal> {
    let numbers = float_list(el, what, func_name)?;
    if numbers.len() % 2 != 0 || numbers.len() < 6 {
        return Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("`{what}` of `APICA::{func_name}` must hold the x and y of three points or more"),
        ));
    }
    Ok(numbers.chunks(2).map(|p| (p[0], p[1])).collect())
}

/// The rectangles `x, y, width, height…` of a list.
fn rectangles(el: &Element, what: &str, func_name: &str) -> Result<Vec<[f64; 4]>, Signal> {
    let numbers = float_list(el, what, func_name)?;
    if numbers.len() % 4 != 0 {
        return Err(Signal::error(
            errors::ARGUMENT_ERROR,
            format!("`{what}` of `APICA::{func_name}` must hold x, y, width and height for each rectangle"),
        ));
    }
    Ok(numbers.chunks(4).map(|r| [r[0], r[1], r[2], r[3]]).collect())
}

/// The point of the segment `a`-`b` closest to `p`.
pub fn closest_on_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    if length == 0.0 {
        return a;
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0);
    (a.0 + t * dx, a.1 + t * dy)
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Whether `p` is inside the polygon (even-odd rule).
pub fn inside_polygon(p: (f64, f64), points: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let mut j = points.len() - 1;
    for i in 0..points.len() {
        let (a, b) = (points[i], points[j]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn segments_cross(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let side = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let (d1, d2) = (side(c, d, a), side(c, d, b));
    let (d3, d4) = (side(a, b, c), side(a, b, d));
    (d1 * d2 <= 0.0) && (d3 * d4 <= 0.0)
}

fn edges(points: &[(f64, f64)]) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
    (0..points.len()).map(move |i| (points[i], points[(i + 1) % points.len()]))
}

/// Whether two polygons, convex or not, touch.
pub fn polygons_collide(first: &[(f64, f64)], second: &[(f64, f64)]) -> bool {
    edges(first).any(|(a, b)| edges(second).any(|(c, d)| segments_cross(a, b, c, d)))
        || inside_polygon(first[0], second)
        || inside_polygon(second[0], first)
}

/// The first rectangle hit by the ray from `origin` along `direction` (its length is the
/// longest distance), with the side hit.
pub fn raycast_rects(origin: (f64, f64), direction: (f64, f64), rects: &[[f64; 4]]) -> Option<Hit> {
    let length = direction.0.hypot(direction.1);
    if length == 0.0 {
        return None;
    }
    let (ux, uy) = (direction.0 / length, direction.1 / length);
    let mut best: Option<Hit> = None;
    for (index, &[x, y, width, height]) in rects.iter().enumerate() {
        // Slabs: the distances where the ray enters and leaves each band.
        let slab = |start: f64, size: f64, from: f64, step: f64| {
            if step == 0.0 {
                return if from >= start && from <= start + size { Some((f64::NEG_INFINITY, f64::INFINITY)) } else { None };
            }
            let (a, b) = ((start - from) / step, (start + size - from) / step);
            Some((a.min(b), a.max(b)))
        };
        let (Some((x_in, x_out)), Some((y_in, y_out))) = (slab(x, width, origin.0, ux), slab(y, height, origin.1, uy)) else {
            continue;
        };
        let (enter, leave) = (x_in.max(y_in), x_out.min(y_out));
        if enter > leave || leave < 0.0 || enter > length {
            continue;
        }
        let at = enter.max(0.0);
        if best.is_some_and(|hit| hit.distance <= at) {
            continue;
        }
        let normal = if at == 0.0 {
            (-ux, -uy)
        } else if x_in > y_in {
            (-ux.signum(), 0.0)
        } else {
            (0.0, -uy.signum())
        };
        best = Some(Hit { point: (origin.0 + ux * at, origin.1 + uy * at), normal, distance: at, index: index as u64 });
    }
    best
}

/// A map of tiles: `tiles` row by row, `columns` cells wide, the tiles of `solid` blocking.
pub struct Tilemap<'a> {
    pub tiles: &'a [i64],
    pub columns: u64,
    pub tile: (f64, f64),
    pub solid: &'a [i64],
}

impl Tilemap<'_> {
    fn blocks(&self, column: i64, row: i64) -> Option<u64> {
        if column < 0 || row < 0 || column as u64 >= self.columns {
            return None;
        }
        let index = row as u64 * self.columns + column as u64;
        let tile = *self.tiles.get(usize::try_from(index).ok()?)?;
        self.solid.contains(&tile).then_some(index)
    }

    /// The first solid tile on the ray (a cell walk), `None` past `direction`'s length.
    pub fn raycast(&self, origin: (f64, f64), direction: (f64, f64)) -> Option<Hit> {
        let length = direction.0.hypot(direction.1);
        let (tw, th) = self.tile;
        if length == 0.0 || tw <= 0.0 || th <= 0.0 || self.columns == 0 {
            return None;
        }
        let (ux, uy) = (direction.0 / length, direction.1 / length);
        let mut cell = ((origin.0 / tw).floor() as i64, (origin.1 / th).floor() as i64);
        if let Some(index) = self.blocks(cell.0, cell.1) {
            return Some(Hit { point: origin, normal: (-ux, -uy), distance: 0.0, index });
        }
        let step = (ux.signum() as i64, uy.signum() as i64);
        let next_edge = |c: i64, size: f64, s: i64| (c + i64::from(s > 0)) as f64 * size;
        let delta = (if ux == 0.0 { f64::INFINITY } else { tw / ux.abs() }, if uy == 0.0 { f64::INFINITY } else { th / uy.abs() });
        let mut t_max = (
            if ux == 0.0 { f64::INFINITY } else { (next_edge(cell.0, tw, step.0) - origin.0) / ux },
            if uy == 0.0 { f64::INFINITY } else { (next_edge(cell.1, th, step.1) - origin.1) / uy },
        );
        for _ in 0..MAX_RAY_CELLS {
            let (at, normal) = if t_max.0 < t_max.1 {
                cell.0 += step.0;
                let at = t_max.0;
                t_max.0 += delta.0;
                (at, (-(step.0 as f64), 0.0))
            } else {
                cell.1 += step.1;
                let at = t_max.1;
                t_max.1 += delta.1;
                (at, (0.0, -(step.1 as f64)))
            };
            if at > length {
                return None;
            }
            if let Some(index) = self.blocks(cell.0, cell.1) {
                return Some(Hit { point: (origin.0 + ux * at, origin.1 + uy * at), normal, distance: at, index });
            }
        }
        None
    }
}

fn tilemap_args<'a>(
    args: &[Element],
    first: usize,
    storage: &'a mut (Vec<i64>, Vec<i64>),
    func_name: &str,
) -> Result<Tilemap<'a>, Signal> {
    storage.0 = int_list(arg(args, first, func_name)?, "tiles", func_name)?;
    let columns = extract_u64(arg(args, first + 1, func_name)?, func_name)?;
    let tile = (extract_f64(arg(args, first + 2, func_name)?, func_name)?, extract_f64(arg(args, first + 3, func_name)?, func_name)?);
    storage.1 = int_list(arg(args, first + 4, func_name)?, "solid", func_name)?;
    Ok(Tilemap { tiles: &storage.0, columns, tile, solid: &storage.1 })
}

/// Runs one of the functions of this module.
pub fn call(bytecode: BuiltinFunctionBytecode, args: &[Element]) -> OperationResult {
    use BuiltinFunctionBytecode as B;
    let name = format!("{bytecode:?}");
    let name = name.as_str();
    let value = match bytecode {
        B::DistanceToLine | B::GetClosestPointOnLine => {
            let [x, y, x1, y1, x2, y2] = float_args(args, name)?;
            let closest = closest_on_segment((x, y), (x1, y1), (x2, y2));
            if bytecode == B::DistanceToLine { float(distance((x, y), closest)) } else { point(closest.0, closest.1) }
        }
        B::DistanceToRect => {
            let [x, y, rx, ry, width, height] = float_args(args, name)?;
            let dx = (rx - x).max(x - (rx + width)).max(0.0);
            let dy = (ry - y).max(y - (ry + height)).max(0.0);
            float(dx.hypot(dy))
        }
        B::BounceVector => {
            let [vx, vy, nx, ny, bounciness] = float_args(args, name)?;
            let length = nx.hypot(ny);
            if length == 0.0 {
                return Err(Signal::error(errors::ARGUMENT_ERROR, "The normal of `APICA::BounceVector` cannot be zero"));
            }
            let (nx, ny) = (nx / length, ny / length);
            let along = vx * nx + vy * ny;
            point(vx - (1.0 + bounciness) * along * nx, vy - (1.0 + bounciness) * along * ny)
        }
        B::GetRectOverlap => {
            let [x1, y1, w1, h1, x2, y2, w2, h2] = float_args(args, name)?;
            let (left, top) = (x1.max(x2), y1.max(y2));
            let (right, bottom) = ((x1 + w1).min(x2 + w2), (y1 + h1).min(y2 + h2));
            if right <= left || bottom <= top {
                null_struct(RECT_STRUCT_NAME)
            } else {
                instance(
                    RECT_STRUCT_NAME,
                    &[("x", float(left)), ("y", float(top)), ("width", float(right - left)), ("height", float(bottom - top))],
                )
            }
        }
        B::DoPolygonsCollide => {
            let first = polygon(arg(args, 0, name)?, "first", name)?;
            let second = polygon(arg(args, 1, name)?, "second", name)?;
            Value::Boolean(Some(polygons_collide(&first, &second)))
        }
        B::CheckCirclePolygonCollision => {
            let [x, y, radius] = float_args(args, name)?;
            let points = polygon(arg(args, 3, name)?, "points", name)?;
            let touches = inside_polygon((x, y), &points)
                || edges(&points).any(|(a, b)| distance((x, y), closest_on_segment((x, y), a, b)) <= radius);
            Value::Boolean(Some(touches))
        }
        B::Raycast => {
            let [x, y, dx, dy] = float_args(args, name)?;
            let rects = rectangles(arg(args, 4, name)?, "rects", name)?;
            raycast_rects((x, y), (dx, dy), &rects).map_or_else(|| null_struct(RAY_HIT_STRUCT_NAME), Hit::value)
        }
        B::RaycastTilemap => {
            let [x, y, dx, dy] = float_args(args, name)?;
            let mut storage = Default::default();
            let map = tilemap_args(args, 4, &mut storage, name)?;
            map.raycast((x, y), (dx, dy)).map_or_else(|| null_struct(RAY_HIT_STRUCT_NAME), Hit::value)
        }
        B::HasLineOfSight => {
            let [x1, y1, x2, y2] = float_args(args, name)?;
            let mut storage = Default::default();
            let map = tilemap_args(args, 4, &mut storage, name)?;
            Value::Boolean(Some(map.raycast((x1, y1), (x2 - x1, y2 - y1)).is_none()))
        }
        _ => return Err(Signal::error(errors::ARGUMENT_ERROR, format!("`APICA::{name}` is not a geometry function"))),
    };
    Ok(Element::init(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rays_hit_the_closest_rectangle() {
        let rects = [[10.0, -5.0, 4.0, 10.0], [5.0, -5.0, 2.0, 10.0]];
        let hit = raycast_rects((0.0, 0.0), (100.0, 0.0), &rects).unwrap();
        assert_eq!((hit.point, hit.normal, hit.index), ((5.0, 0.0), (-1.0, 0.0), 1));
        assert!(raycast_rects((0.0, 0.0), (4.0, 0.0), &rects).is_none());
        assert!(raycast_rects((0.0, 0.0), (0.0, 100.0), &rects).is_none());
        let hit = raycast_rects((6.0, -20.0), (0.0, 100.0), &rects).unwrap();
        assert_eq!((hit.point, hit.normal), ((6.0, -5.0), (0.0, -1.0)));
    }

    #[test]
    fn rays_go_through_tilemaps() {
        // 4 columns: a wall in the third one.
        let tiles = [0, 0, 1, 0, 0, 0, 1, 0];
        let map = Tilemap { tiles: &tiles, columns: 4, tile: (10.0, 10.0), solid: &[1] };
        let hit = map.raycast((5.0, 5.0), (100.0, 0.0)).unwrap();
        assert_eq!((hit.point, hit.normal, hit.index), ((20.0, 5.0), (-1.0, 0.0), 2));
        assert!(map.raycast((5.0, 5.0), (10.0, 0.0)).is_none());
        assert!(map.raycast((5.0, 5.0), (0.0, 15.0)).is_none());
    }

    #[test]
    fn polygons() {
        let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let inner = [(2.0, 2.0), (3.0, 2.0), (3.0, 3.0)];
        let far = [(20.0, 20.0), (30.0, 20.0), (30.0, 30.0)];
        assert!(polygons_collide(&square, &inner));
        assert!(!polygons_collide(&square, &far));
        assert!(inside_polygon((5.0, 5.0), &square) && !inside_polygon((15.0, 5.0), &square));
        assert_eq!(closest_on_segment((5.0, 5.0), (0.0, 0.0), (10.0, 0.0)), (5.0, 0.0));
    }
}
