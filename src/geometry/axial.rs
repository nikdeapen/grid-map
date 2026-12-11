/// Gets the axial coordinates `q` and `r` rounded to the nearest tile.
///
/// # Note
/// - Of the 3 cube coordinates, the one that rounds the farthest is set from the other 2.
pub(crate) fn round_axial(q: f64, r: f64) -> [i64; 2] {
    let s: f64 = -q - r;
    let (rq, rr, rs): (f64, f64, f64) = (q.round(), r.round(), s.round());
    let (dq, dr, ds): (f64, f64, f64) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        [(-rr - rs) as i64, rr as i64]
    } else if dr > ds {
        [rq as i64, (-rq - rs) as i64]
    } else {
        [rq as i64, rr as i64]
    }
}
