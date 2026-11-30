//! Completes a font with the accented Latin letters it lacks: Turkish ğ ş ı İ, the rest of
//! Latin Extended-A, Romanian ș ț and any missing Latin-1 letter. New letters are composites
//! of the font's own letters and accents; an accent the font lacks is cut from one of its
//! accented letters, or drawn to its stroke weight. The output is always TrueType: CFF
//! outlines are converted, TrueType glyphs and their hinting are kept as they are.

use kurbo::{Affine, Arc, BezPath, CubicBez, Line, ParamCurve, PathEl, Point, Shape};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::types::{FWord, Tag, UfWord, Version16Dot16};
use skrifa::raw::{FontData, TableProvider};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use write_fonts::from_obj::{FromObjRef, ToOwnedTable};
use write_fonts::tables::cmap::Cmap;
use write_fonts::tables::glyf::{Anchor, Bbox, Component, ComponentFlags, CompositeGlyph, GlyfLocaBuilder, Glyph, SimpleGlyph, Transform};
use write_fonts::tables::head::Head;
use write_fonts::tables::hhea::Hhea;
use write_fonts::tables::hmtx::{Hmtx, LongMetric};
use write_fonts::tables::maxp::Maxp;
use write_fonts::tables::post::Post;
use write_fonts::FontBuilder;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Mark {
    Grave,
    Acute,
    Circumflex,
    Tilde,
    Macron,
    Breve,
    Dot,
    Dieresis,
    Ring,
    DoubleAcute,
    Caron,
    Apostrophe, // the caron of ď ľ Ľ ť
    Cedilla,
    Ogonek,
    CommaBelow,
    MiddleDot,
}
use Mark::*;

/// Letters composed when the font lacks them: (letter, base letter, mark).
/// Lowercase i and j take the dotless forms under marks above.
#[rustfmt::skip]
pub(crate) const LETTERS: &[(char, char, Mark)] = &[
    // Latin-1
    ('À','A',Grave), ('Á','A',Acute), ('Â','A',Circumflex), ('Ã','A',Tilde), ('Ä','A',Dieresis), ('Å','A',Ring),
    ('Ç','C',Cedilla), ('È','E',Grave), ('É','E',Acute), ('Ê','E',Circumflex), ('Ë','E',Dieresis),
    ('Ì','I',Grave), ('Í','I',Acute), ('Î','I',Circumflex), ('Ï','I',Dieresis), ('Ñ','N',Tilde),
    ('Ò','O',Grave), ('Ó','O',Acute), ('Ô','O',Circumflex), ('Õ','O',Tilde), ('Ö','O',Dieresis),
    ('Ù','U',Grave), ('Ú','U',Acute), ('Û','U',Circumflex), ('Ü','U',Dieresis), ('Ý','Y',Acute),
    ('à','a',Grave), ('á','a',Acute), ('â','a',Circumflex), ('ã','a',Tilde), ('ä','a',Dieresis), ('å','a',Ring),
    ('ç','c',Cedilla), ('è','e',Grave), ('é','e',Acute), ('ê','e',Circumflex), ('ë','e',Dieresis),
    ('ì','ı',Grave), ('í','ı',Acute), ('î','ı',Circumflex), ('ï','ı',Dieresis), ('ñ','n',Tilde),
    ('ò','o',Grave), ('ó','o',Acute), ('ô','o',Circumflex), ('õ','o',Tilde), ('ö','o',Dieresis),
    ('ù','u',Grave), ('ú','u',Acute), ('û','u',Circumflex), ('ü','u',Dieresis), ('ý','y',Acute), ('ÿ','y',Dieresis),
    // Latin Extended-A
    ('Ā','A',Macron), ('ā','a',Macron), ('Ă','A',Breve), ('ă','a',Breve), ('Ą','A',Ogonek), ('ą','a',Ogonek),
    ('Ć','C',Acute), ('ć','c',Acute), ('Ĉ','C',Circumflex), ('ĉ','c',Circumflex), ('Ċ','C',Dot), ('ċ','c',Dot),
    ('Č','C',Caron), ('č','c',Caron), ('Ď','D',Caron), ('ď','d',Apostrophe),
    ('Ē','E',Macron), ('ē','e',Macron), ('Ĕ','E',Breve), ('ĕ','e',Breve), ('Ė','E',Dot), ('ė','e',Dot),
    ('Ę','E',Ogonek), ('ę','e',Ogonek), ('Ě','E',Caron), ('ě','e',Caron),
    ('Ĝ','G',Circumflex), ('ĝ','g',Circumflex), ('Ğ','G',Breve), ('ğ','g',Breve), ('Ġ','G',Dot), ('ġ','g',Dot),
    ('Ģ','G',CommaBelow), ('ģ','g',Acute), ('Ĥ','H',Circumflex), ('ĥ','h',Circumflex),
    ('Ĩ','I',Tilde), ('ĩ','ı',Tilde), ('Ī','I',Macron), ('ī','ı',Macron), ('Ĭ','I',Breve), ('ĭ','ı',Breve),
    ('Į','I',Ogonek), ('į','i',Ogonek), ('İ','I',Dot), ('Ĵ','J',Circumflex), ('ĵ','ȷ',Circumflex),
    ('Ķ','K',CommaBelow), ('ķ','k',CommaBelow), ('Ĺ','L',Acute), ('ĺ','l',Acute), ('Ļ','L',CommaBelow), ('ļ','l',CommaBelow),
    ('Ľ','L',Apostrophe), ('ľ','l',Apostrophe), ('Ŀ','L',MiddleDot), ('ŀ','l',MiddleDot),
    ('Ń','N',Acute), ('ń','n',Acute), ('Ņ','N',CommaBelow), ('ņ','n',CommaBelow), ('Ň','N',Caron), ('ň','n',Caron),
    ('Ō','O',Macron), ('ō','o',Macron), ('Ŏ','O',Breve), ('ŏ','o',Breve), ('Ő','O',DoubleAcute), ('ő','o',DoubleAcute),
    ('Ŕ','R',Acute), ('ŕ','r',Acute), ('Ŗ','R',CommaBelow), ('ŗ','r',CommaBelow), ('Ř','R',Caron), ('ř','r',Caron),
    ('Ś','S',Acute), ('ś','s',Acute), ('Ŝ','S',Circumflex), ('ŝ','s',Circumflex), ('Ş','S',Cedilla), ('ş','s',Cedilla),
    ('Š','S',Caron), ('š','s',Caron), ('Ţ','T',Cedilla), ('ţ','t',Cedilla), ('Ť','T',Caron), ('ť','t',Apostrophe),
    ('Ũ','U',Tilde), ('ũ','u',Tilde), ('Ū','U',Macron), ('ū','u',Macron), ('Ŭ','U',Breve), ('ŭ','u',Breve),
    ('Ů','U',Ring), ('ů','u',Ring), ('Ű','U',DoubleAcute), ('ű','u',DoubleAcute), ('Ų','U',Ogonek), ('ų','u',Ogonek),
    ('Ŵ','W',Circumflex), ('ŵ','w',Circumflex), ('Ŷ','Y',Circumflex), ('ŷ','y',Circumflex), ('Ÿ','Y',Dieresis),
    ('Ź','Z',Acute), ('ź','z',Acute), ('Ż','Z',Dot), ('ż','z',Dot), ('Ž','Z',Caron), ('ž','z',Caron),
    // Romanian (Latin Extended-B)
    ('Ș','S',CommaBelow), ('ș','s',CommaBelow), ('Ț','T',CommaBelow), ('ț','t',CommaBelow),
];

/// Letters drawn as a base letter with a bar or slash through its stem.
pub(crate) const BARRED: &[char] = &['Ł', 'ł', 'Đ', 'đ', 'Ħ', 'ħ', 'Ŧ', 'ŧ'];

/// The spacing accent glyphs that stand for a mark as they are, best first.
fn accent_chars(m: Mark) -> &'static [char] {
    match m {
        Grave => &['`'],
        Acute => &['´'],
        Circumflex => &['ˆ'],
        Tilde => &['˜'],
        Macron => &['¯', 'ˉ'],
        Breve => &['˘'],
        Dot => &['˙'],
        Dieresis => &['¨'],
        Ring => &['˚'],
        DoubleAcute => &['˝'],
        Caron => &['ˇ'],
        Apostrophe => &['’', '\''],
        Cedilla => &['¸'],
        Ogonek => &['˛'],
        MiddleDot => &['·'],
        CommaBelow => &[], // the comma moved below the baseline, made in `find_mark`
    }
}

/// Accented letters a font is likely to have, to cut a missing accent from.
fn accented_letters(m: Mark) -> &'static str {
    match m {
        Acute => "áéíóúý",
        Grave => "àèìòù",
        Circumflex => "âêîôû",
        Tilde => "ãñõ",
        Dieresis => "äëïöüÿ",
        Ring => "å",
        Caron => "šž",
        Cedilla => "ç",
        _ => "",
    }
}

/// The font with its missing letters added, and which letters those were.
pub struct Completed {
    pub data: Vec<u8>,
    pub added: Vec<char>,
}

struct PathPen(BezPath);

impl OutlinePen for PathPen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((x as f64, y as f64));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((x as f64, y as f64));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to((cx as f64, cy as f64), (x as f64, y as f64));
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.curve_to((cx0 as f64, cy0 as f64), (cx1 as f64, cy1 as f64), (x as f64, y as f64));
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}

/// TrueType needs quadratic curves: cubic segments are approximated within half a unit.
fn to_quadratic(path: &BezPath) -> BezPath {
    let (mut out, mut last, mut start) = (BezPath::new(), Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                out.move_to(p);
                (last, start) = (p, p);
            }
            PathEl::LineTo(p) => {
                out.line_to(p);
                last = p;
            }
            PathEl::QuadTo(c, p) => {
                out.quad_to(c, p);
                last = p;
            }
            PathEl::CurveTo(c1, c2, p) => {
                for (_, _, q) in CubicBez::new(last, c1, c2, p).to_quads(0.5) {
                    out.quad_to(q.p1, q.p2);
                }
                last = p;
            }
            PathEl::ClosePath => {
                out.close_path();
                last = start;
            }
        }
    }
    out
}

fn subpaths(path: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for &el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        out.last_mut().expect("pushed above").push(el);
    }
    out
}

/// The contours of `path` that `keep` accepts by bounding box; None unless some, not all, are.
fn some_contours(path: &BezPath, keep: impl Fn(kurbo::Rect) -> bool) -> Option<BezPath> {
    let parts = subpaths(path);
    let kept: Vec<&BezPath> = parts.iter().filter(|p| keep(p.bounding_box())).collect();
    (!kept.is_empty() && kept.len() < parts.len()).then(|| kept.iter().flat_map(|p| p.elements().iter().copied()).collect())
}

/// What hangs below the line at `y`, each piece closed along the line: a cedilla drawn as one
/// contour with its letter.
fn cut_below(path: &BezPath, y: f64) -> Option<BezPath> {
    let line = Line::new((-1e5, y), (1e5, y));
    let mut out = BezPath::new();
    for sub in subpaths(path) {
        // the contour split where it crosses the line
        let mut pieces = Vec::new();
        for seg in sub.segments() {
            let mut ts: Vec<f64> = seg.intersect_line(line).iter().map(|i| i.segment_t).filter(|t| *t > 1e-6 && *t < 1.0 - 1e-6).collect();
            ts.sort_by(f64::total_cmp);
            let mut t0 = 0.0;
            for t in ts.into_iter().chain([1.0]) {
                pieces.push(seg.subsegment(t0..t));
                t0 = t;
            }
        }
        let below: Vec<bool> = pieces.iter().map(|p| p.eval(0.5).y < y).collect();
        let n = pieces.len();
        // walk the loop from a piece where it dips below, so no run is cut in two
        let Some(start) = (0..n).find(|&i| below[i] && !below[(i + n - 1) % n]) else { continue };
        let mut open = false;
        for k in 0..n {
            let i = (start + k) % n;
            if below[i] {
                if !open {
                    out.move_to(pieces[i].start());
                    open = true;
                }
                out.push(pieces[i].as_path_el());
            } else if open {
                out.close_path();
                open = false;
            }
        }
        if open {
            out.close_path();
        }
    }
    (!out.elements().is_empty()).then_some(out)
}

/// Where a horizontal line at `y` crosses the outline, left to right.
fn crossings(path: &BezPath, y: f64) -> Vec<f64> {
    let line = Line::new((-1e5, y), (1e5, y));
    let mut xs: Vec<f64> = path.segments().flat_map(|s| s.intersect_line(line)).map(|i| line.eval(i.line_t).x).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1.0); // a crossing at a joint is found by both segments
    xs
}

fn moved(path: &BezPath, dx: f64, dy: f64) -> BezPath {
    let mut p = path.clone();
    p.apply_affine(Affine::translate((dx, dy)));
    p
}

/// A reflected copy, turned back to the font's contour direction (a reflection reverses it).
fn reflected(path: &BezPath, a: Affine) -> BezPath {
    let mut p = path.clone();
    p.apply_affine(a);
    p.reverse_subpaths()
}

fn polygon(points: &[(f64, f64)]) -> BezPath {
    let mut p = BezPath::new();
    p.move_to(points[0]);
    points[1..].iter().for_each(|&q| p.line_to(q));
    p.close_path();
    p
}

fn bbox_of(g: &Glyph) -> Option<Bbox> {
    match g {
        Glyph::Simple(s) => Some(s.bbox),
        Glyph::Composite(c) => Some(c.bbox),
        Glyph::Empty => None,
    }
}

fn center(b: &Bbox) -> f64 {
    (b.x_min as f64 + b.x_max as f64) / 2.0
}

/// The glyphs being built, each with its outline for measuring and cutting.
struct Glyphs {
    glyphs: Vec<Glyph>,
    paths: Vec<BezPath>,
    advances: Vec<u16>,
}

impl Glyphs {
    fn add(&mut self, glyph: Glyph, path: BezPath, advance: u16) -> GlyphId {
        self.glyphs.push(glyph);
        self.paths.push(path);
        self.advances.push(advance);
        GlyphId::new(self.glyphs.len() as u32 - 1)
    }
    fn add_outline(&mut self, path: BezPath, advance: u16) -> Option<GlyphId> {
        let g = SimpleGlyph::from_bezpath(&path).ok()?;
        Some(self.add(Glyph::Simple(g), path, advance))
    }
    fn bbox(&self, g: GlyphId) -> Option<Bbox> {
        bbox_of(self.glyphs.get(g.to_u32() as usize)?)
    }
    fn path(&self, g: GlyphId) -> &BezPath {
        &self.paths[g.to_u32() as usize]
    }
    fn advance(&self, g: GlyphId) -> u16 {
        self.advances[g.to_u32() as usize]
    }
    /// The base glyph at the origin plus marks at offsets.
    fn composite(&self, base: GlyphId, advance: u16, marks: &[(GlyphId, f64, f64)]) -> Option<CompositeGlyph> {
        let flags = ComponentFlags { use_my_metrics: advance == self.advance(base), ..Default::default() };
        let mut parts = vec![(Component::new(base, Anchor::Offset { x: 0, y: 0 }, Transform::default(), flags), self.bbox(base)?)];
        for &(g, dx, dy) in marks {
            let (a, x, y) = (self.bbox(g)?, dx.round() as i16, dy.round() as i16);
            let moved = Bbox { x_min: a.x_min + x, y_min: a.y_min + y, x_max: a.x_max + x, y_max: a.y_max + y };
            parts.push((Component::new(g, Anchor::Offset { x, y }, Transform::default(), ComponentFlags::default()), moved));
        }
        CompositeGlyph::try_from_iter(parts).ok()
    }
}

struct Metrics {
    upem: f64,
    x_height: f64,
    lift: f64,    // share of (letter height − x-height) an accent moves up for a capital or ascender

    stroke: f64,  // the hyphen's thickness: drawn accents and bars use it
    o_width: f64, // drawn accents are sized from the o
    sign: f64,    // signed-area sign of the font's outer contours, to draw in its direction
}

/// The glyph of an accent for lowercase letters (positioned above the x-height, or below the
/// baseline): the font's own spacing accent, else cut from one of its accented letters, else
/// made from another accent or drawn.
fn find_mark(m: Mark, g: &mut Glyphs, map: &BTreeMap<char, GlyphId>, marks: &BTreeMap<Mark, GlyphId>, mt: &Metrics) -> Option<GlyphId> {
    if let Some(&id) = accent_chars(m).iter().filter_map(|c| map.get(c)).find(|&&id| g.bbox(id).is_some()) {
        return Some(id);
    }
    for c in accented_letters(m).chars() {
        let Some(&id) = map.get(&c) else { continue };
        let below = m == Cedilla;
        if let Some(cut) = some_contours(g.path(id), |r| if below { r.y1 < mt.x_height * 0.08 } else { r.y0 > mt.x_height * 0.8 }) {
            return g.add_outline(cut, 0);
        }
    }
    let glyph = |c: char| map.get(&c).and_then(|&id| Some((g.path(id).clone(), g.bbox(id)?)));
    let mark = |k: Mark| marks.get(&k).and_then(|&id| Some((g.path(id).clone(), g.bbox(id)?)));
    let bottom = mark(Acute).map_or(mt.x_height + mt.upem * 0.06, |(_, b)| b.y_min as f64);
    let (w, t) = (mt.o_width, mt.stroke);
    let orient = |p: BezPath| if p.area().signum() == mt.sign { p } else { p.reverse_subpaths() };
    let path = match m {
        Caron => {
            let (p, b) = mark(Circumflex)?; // a circumflex turned upside down
            reflected(&p, Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, (b.y_min + b.y_max) as f64]))
        }
        DoubleAcute => {
            let (p, b) = mark(Acute)?;
            let shift = (b.x_max - b.x_min) as f64 * 0.32;
            let mut two = moved(&p, -shift, 0.0);
            two.extend(moved(&p, shift, 0.0));
            two
        }
        Dot => {
            let (p, b) = glyph('.')?;
            moved(&p, 0.0, bottom - b.y_min as f64)
        }
        Ring => {
            let (p, b) = glyph('°')?;
            moved(&p, 0.0, bottom - b.y_min as f64)
        }
        MiddleDot => {
            let (p, b) = glyph('.')?;
            moved(&p, 0.0, mt.x_height / 2.0 - (b.y_min + b.y_max) as f64 / 2.0)
        }
        CommaBelow => {
            let (mut p, b) = glyph(',')?;
            p.apply_affine(Affine::scale((mt.x_height * 0.55 / (b.y_max - b.y_min) as f64).min(1.0))); // a display face's big comma, smaller
            let top = p.bounding_box().y1;
            moved(&p, 0.0, -mt.upem * 0.03 - top)
        }
        Cedilla => {
            // the cedilla of ç cut off below the c, its top tucked into the base letter's stroke
            let bottom_c = map.get(&'c').and_then(|&id| g.bbox(id)).map_or(0.0, |b| b.y_min as f64);
            match map.get(&'ç').and_then(|&id| cut_below(g.path(id), bottom_c - mt.upem * 0.01)) {
                Some(p) => {
                    let top = p.bounding_box().y1;
                    moved(&p, 0.0, mt.stroke * 0.3 - top)
                }
                None => return marks.get(&CommaBelow).copied(), // ş drawn as ș
            }
        }
        Ogonek => reflected(&mark(Cedilla)?.0, Affine::FLIP_X), // a mirrored cedilla hooks the ogonek's way
        Macron => orient(polygon(&[(-w * 0.35, bottom), (-w * 0.35, bottom + t * 0.9), (w * 0.35, bottom + t * 0.9), (w * 0.35, bottom)])),
        Breve => {
            // a cup: the lower halves of two ellipses a stroke apart
            let (rx, ry, t) = (w * 0.3, w * 0.25, t * 0.9);
            let mut p = BezPath::new();
            p.move_to((-rx, bottom + ry));
            p.extend(Arc::new((0.0, bottom + ry), (rx, ry), PI, PI, 0.0).append_iter(0.1));
            p.line_to((rx - t, bottom + ry));
            p.extend(Arc::new((0.0, bottom + ry), (rx - t, (ry - t).max(ry * 0.3)), 0.0, -PI, 0.0).append_iter(0.1));
            p.close_path();
            orient(to_quadratic(&p))
        }
        _ => return None,
    };
    g.add_outline(path, 0)
}

/// An accented letter: the base with the mark placed for it.
fn compose(base_char: char, mark: Mark, g: &Glyphs, map: &BTreeMap<char, GlyphId>, marks: &BTreeMap<Mark, GlyphId>, mt: &Metrics) -> Option<(CompositeGlyph, u16)> {
    let base = *map.get(&base_char)?;
    let (b, m) = (g.bbox(base)?, *marks.get(&mark)?);
    let a = g.bbox(m)?;
    let gap = mt.upem * 0.02;
    // capitals and ascender letters: accents drawn for the x-height go up (a little less than the difference)
    let tall = b.y_max as f64 - mt.x_height;
    let raise = if tall > mt.upem * 0.05 { tall * mt.lift } else { 0.0 };
    let centered = center(&b) - center(&a);
    let mut advance = g.advance(base);
    let mut after = |x: f64| {
        let dx = x + gap - a.x_min as f64; // placed right of x, widening the letter if needed
        advance = advance.max((dx + a.x_max as f64 + gap).round() as u16);
        dx
    };
    let (dx, dy) = match mark {
        Cedilla | CommaBelow => (centered, 0.0),
        Ogonek => ((b.x_max - a.x_max) as f64, 0.0),
        Apostrophe => {
            // right of the stem top (an L's stem, not its foot)
            let stem = crossings(g.path(base), b.y_max as f64 * 0.9).get(1).copied().unwrap_or(b.x_max as f64);
            (after(stem), 0.0)
        }
        MiddleDot if base_char.is_uppercase() => (b.x_min as f64 + (b.x_max - b.x_min) as f64 * 0.55 - center(&a), raise * 0.5),
        MiddleDot => (after(b.x_max as f64), 0.0),
        _ => (centered, raise),
    };
    Some((g.composite(base, advance, &[(m, dx, dy)])?, advance))
}

/// A letter with a bar or slash through the stem (Ł ł Đ đ Ħ ħ Ŧ ŧ), drawn to the font's
/// stroke weight; the stem is measured where the bar crosses it.
fn barred(ch: char, g: &mut Glyphs, map: &BTreeMap<char, GlyphId>, mt: &Metrics) -> Option<(CompositeGlyph, u16)> {
    // base, slanted, bar ends beyond the stem in stem widths (left, right)
    let (base_char, slash, left, right) = match ch {
        'Ł' => ('L', true, 0.9, 1.2),
        'ł' => ('l', true, 1.0, 1.0),
        'Đ' => ('D', false, 0.5, 1.3),
        'đ' => ('d', false, 1.4, 0.5),
        'Ħ' => ('H', false, 0.35, 0.35),
        'ħ' => ('h', false, 0.9, 0.9),
        'Ŧ' => ('T', false, 1.5, 1.5),
        _ => ('t', false, 1.0, 1.0),
    };
    let base = *map.get(&base_char)?;
    let top = g.bbox(base)?.y_max as f64;
    let y = match ch {
        'Ł' => top * 0.45,
        'ł' => top * 0.55,
        'Ħ' => top * 0.76,
        'đ' | 'ħ' => (mt.x_height + top) / 2.0,
        'ŧ' => mt.x_height * 0.42,
        _ => top * 0.48,
    };
    let xs = crossings(g.path(base), y);
    let (s0, s1) = match ch {
        'đ' => (*xs.get(xs.len().checked_sub(2)?)?, *xs.last()?), // d's stem is on the right
        _ => (*xs.first()?, *xs.get(1)?),
    };
    let sw = s1 - s0;
    let (x0, x1) = if ch == 'Ħ' { (s0 - left * sw, xs.last()? + right * sw) } else { (s0 - left * sw, s1 + right * sw) };
    let (t, rise) = (mt.stroke * 0.85, if slash { (x1 - x0) * 0.45 } else { 0.0 });
    let (ya, yb) = (y - rise / 2.0, y + rise / 2.0);
    let mut bar = polygon(&[(x0, ya - t / 2.0), (x0, ya + t / 2.0), (x1, yb + t / 2.0), (x1, yb - t / 2.0)]);
    if bar.area().signum() != mt.sign {
        bar = bar.reverse_subpaths();
    }
    let advance = g.advance(base).max((x1 + mt.upem * 0.02).round() as u16);
    let bar = g.add_outline(bar, 0)?;
    Some((g.composite(base, advance, &[(bar, 0.0, 0.0)])?, advance))
}

/// Adds the missing letters. Fails only on fonts it can't read; a font that already has
/// every letter comes back with `added` empty.
pub fn complete(data: &[u8]) -> Result<Completed, String> {
    let err = |e: &dyn std::fmt::Display| e.to_string();
    let font = FontRef::new(data).map_err(|e| err(&e))?;
    let is_cff = font.table_data(Tag::new(b"CFF ")).is_some();
    let truetype = font.glyf().ok().zip(font.loca(None).ok());
    let num_glyphs = font.maxp().map_err(|e| err(&e))?.num_glyphs() as usize;
    let upem = font.head().map_err(|e| err(&e))?.units_per_em() as f64;
    let mut map: BTreeMap<char, GlyphId> =
        font.charmap().mappings().filter_map(|(cp, g)| Some((char::from_u32(cp)?, g))).collect();

    let hhea = font.hhea().map_err(|e| err(&e))?;
    let hmtx = font.hmtx().map_err(|e| err(&e))?;
    let metrics = hmtx.h_metrics();
    let last = (hhea.number_of_h_metrics() as usize).clamp(1, metrics.len().max(1)) - 1;
    let advances = (0..num_glyphs).map(|g| metrics.get(g.min(last)).map(|m| m.advance()).unwrap_or(0)).collect();

    // every glyph: TrueType ones kept as they are (hinting included), CFF ones converted;
    // the outlines (composites resolved) are for measuring and cutting accents
    let outlines = font.outline_glyphs();
    let mut g = Glyphs { glyphs: Vec::with_capacity(num_glyphs + 200), paths: Vec::new(), advances };
    for gid in 0..num_glyphs {
        let id = GlyphId::new(gid as u32);
        let mut pen = PathPen(BezPath::new());
        if let Some(o) = outlines.get(id) {
            o.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen)
                .map_err(|e| format!("glyph {gid}: {e}"))?;
        }
        let mut path = to_quadratic(&pen.0);
        if is_cff {
            path = path.reverse_subpaths(); // PostScript winds outer contours the other way round
        }
        let glyph = match &truetype {
            Some((glyf, loca)) => match loca.get_glyf(id, glyf).map_err(|e| format!("glyph {gid}: {e}"))? {
                Some(raw) => Glyph::from_obj_ref(&raw, FontData::new(&[])),
                None => Glyph::Empty,
            },
            None if path.elements().is_empty() => Glyph::Empty,
            None => Glyph::Simple(SimpleGlyph::from_bezpath(&path).map_err(|e| format!("glyph {gid}: {e:?}"))?),
        };
        g.glyphs.push(glyph);
        g.paths.push(path);
    }

    let size = |c: char| map.get(&c).and_then(|&id| g.bbox(id));
    let x_height = size('x')
        .map(|b| b.y_max as f64)
        .or_else(|| font.os2().ok().and_then(|o| o.sx_height()).map(f64::from).filter(|h| *h > 0.0))
        .unwrap_or(upem * 0.5);
    let cap = size('H').map_or(upem * 0.7, |b| b.y_max as f64);
    let mt = Metrics {
        upem,
        x_height,
        // how far the font itself lifts an accent for a capital: the bottom of Á's over á's
        lift: [('Á', 'á'), ('Ä', 'ä'), ('Ã', 'ã'), ('Â', 'â')]
            .iter()
            .find_map(|&(u, l)| {
                let bottom = |c: char, above: f64| {
                    map.get(&c).and_then(|&id| some_contours(g.path(id), |r| r.y0 > above)).map(|p| p.bounding_box().y0)
                };
                Some((bottom(u, cap * 0.9)? - bottom(l, x_height * 0.8)?) / (cap - x_height))
            })
            .unwrap_or(0.8)
            .clamp(0.6, 1.0),
        stroke: size('-').map(|b| (b.y_max - b.y_min) as f64).filter(|t| *t > 0.0).unwrap_or(upem * 0.07),
        o_width: size('o').map(|b| (b.x_max - b.x_min) as f64).unwrap_or(upem * 0.45),
        sign: ['.', 'l', 'I'].iter().find_map(|c| map.get(c)).map_or(-1.0, |&id| g.path(id).area().signum()),
    };
    let mut added = Vec::new();

    // dotless ı and ȷ: the stems of i and j without the dot
    for (dotless, dotted) in [('ı', 'i'), ('ȷ', 'j')] {
        if let (None, Some(&id)) = (map.get(&dotless), map.get(&dotted)) {
            if let Some(stem) = some_contours(g.path(id), |r| r.y0 < mt.x_height * 0.5) {
                if let Some(new) = g.add_outline(stem, g.advance(id)) {
                    map.insert(dotless, new);
                    added.push(dotless);
                }
            }
        }
    }
    // marks in dependency order: acute first (it sets the accent height), then those made from others
    let mut marks = BTreeMap::new();
    for m in [Acute, Grave, Circumflex, Tilde, Dieresis, Ring, Caron, DoubleAcute, Dot, Macron, Breve, CommaBelow, Cedilla, Ogonek, Apostrophe, MiddleDot] {
        if let Some(id) = find_mark(m, &mut g, &map, &marks, &mt) {
            marks.insert(m, id);
        }
    }
    for &(ch, base, mark) in LETTERS {
        if map.contains_key(&ch) {
            continue;
        }
        if let Some((glyph, advance)) = compose(base, mark, &g, &map, &marks, &mt) {
            map.insert(ch, g.add(Glyph::Composite(glyph), BezPath::new(), advance));
            added.push(ch);
        }
    }
    if let (None, Some(&eth)) = (map.get(&'Đ'), map.get(&'Ð')) {
        map.insert('Đ', eth); // Croatian Đ is drawn exactly like Icelandic Ð
        added.push('Đ');
    }
    for &ch in BARRED {
        if map.contains_key(&ch) {
            continue;
        }
        if let Some((glyph, advance)) = barred(ch, &mut g, &map, &mt) {
            map.insert(ch, g.add(Glyph::Composite(glyph), BezPath::new(), advance));
            added.push(ch);
        }
    }
    if added.is_empty() {
        return Ok(Completed { data: data.to_vec(), added });
    }
    Ok(Completed { data: build(&font, &g.glyphs, &g.advances, &map)?, added })
}

/// (points, contours, components, depth) of a glyph with its components resolved.
fn counts(glyphs: &[Glyph], g: &Glyph, limit: u8) -> (usize, usize, usize, usize) {
    match g {
        Glyph::Simple(s) => (s.contours.iter().map(|c| c.len()).sum(), s.contours.len(), 0, 0),
        Glyph::Composite(c) if limit > 0 => c.components().iter().fold((0, 0, 0, 0), |t, k| {
            let (p, n, _, d) = glyphs.get(k.glyph.to_u32() as usize).map_or((0, 0, 0, 0), |x| counts(glyphs, x, limit - 1));
            (t.0 + p, t.1 + n, t.2 + 1, t.3.max(d + 1))
        }),
        _ => (0, 0, 0, 0),
    }
}

/// Writes the new TrueType font: rebuilt outline/metric/mapping tables, everything else copied.
fn build(font: &FontRef, glyphs: &[Glyph], advances: &[u16], map: &BTreeMap<char, GlyphId>) -> Result<Vec<u8>, String> {
    let err = |e: &dyn std::fmt::Display| e.to_string();
    let mut loca_builder = GlyfLocaBuilder::new();
    for g in glyphs {
        loca_builder.add_glyph(g).map_err(|e| err(&e))?;
    }
    let (glyf, loca, loca_format) = loca_builder.build();

    let mut most = [0usize; 6]; // points, contours, composite points, composite contours, components, depth
    let (mut bounds, mut max_advance, mut min_lsb, mut min_rsb, mut max_extent) = (None::<Bbox>, 0u16, i16::MAX, i16::MAX, i16::MIN);
    let mut long_metrics = Vec::with_capacity(glyphs.len());
    for (g, &advance) in glyphs.iter().zip(advances) {
        let (p, n, k, d) = counts(glyphs, g, 8);
        let at = if matches!(g, Glyph::Composite(_)) { 2 } else { 0 };
        for (i, v) in [(at, p), (at + 1, n), (4, k), (5, d)] {
            most[i] = most[i].max(v);
        }
        let bbox = bbox_of(g);
        if let Some(b) = bbox {
            bounds = Some(bounds.map_or(b, |u| u.union(b)));
            min_lsb = min_lsb.min(b.x_min);
            min_rsb = min_rsb.min((advance as i32 - b.x_max as i32) as i16);
            max_extent = max_extent.max(b.x_max);
        }
        max_advance = max_advance.max(advance);
        long_metrics.push(LongMetric::new(advance, bbox.map(|b| b.x_min).unwrap_or(0)));
    }
    let bounds = bounds.unwrap_or_default();

    let mut head: Head = font.head().map_err(|e| err(&e))?.to_owned_table();
    head.index_to_loc_format = loca_format as i16;
    (head.x_min, head.y_min, head.x_max, head.y_max) = (bounds.x_min, bounds.y_min, bounds.x_max, bounds.y_max);

    let mut hhea: Hhea = font.hhea().map_err(|e| err(&e))?.to_owned_table();
    hhea.number_of_h_metrics = glyphs.len() as u16;
    hhea.advance_width_max = UfWord::new(max_advance);
    if min_lsb != i16::MAX {
        hhea.min_left_side_bearing = FWord::new(min_lsb);
        hhea.min_right_side_bearing = FWord::new(min_rsb);
        hhea.x_max_extent = FWord::new(max_extent);
    }

    // a CFF font's maxp has only the glyph count; a TrueType one keeps its hinting limits
    let mut maxp: Maxp = font.maxp().map_err(|e| err(&e))?.to_owned_table();
    let at_least = |v: Option<u16>, n: usize| Some(v.unwrap_or(0).max(n.min(u16::MAX as usize) as u16));
    maxp.num_glyphs = glyphs.len() as u16;
    maxp.max_points = at_least(maxp.max_points, most[0]);
    maxp.max_contours = at_least(maxp.max_contours, most[1]);
    maxp.max_composite_points = at_least(maxp.max_composite_points, most[2]);
    maxp.max_composite_contours = at_least(maxp.max_composite_contours, most[3]);
    maxp.max_component_elements = at_least(maxp.max_component_elements, most[4]);
    maxp.max_component_depth = at_least(maxp.max_component_depth, most[5]);
    maxp.max_zones = maxp.max_zones.or(Some(2));
    for v in [
        &mut maxp.max_twilight_points,
        &mut maxp.max_storage,
        &mut maxp.max_function_defs,
        &mut maxp.max_instruction_defs,
        &mut maxp.max_stack_elements,
        &mut maxp.max_size_of_instructions,
    ] {
        *v = v.or(Some(0));
    }

    let mut post: Post = font.post().map_err(|e| err(&e))?.to_owned_table();
    post.version = Version16Dot16::VERSION_3_0; // no glyph names
    post.num_glyphs = None;
    post.glyph_name_index = None;
    post.string_data = None;

    let cmap = Cmap::from_mappings(map.iter().map(|(&c, &g)| (c, g))).map_err(|e| err(&e))?;
    let hmtx = Hmtx::new(long_metrics, Vec::new());

    let mut builder = FontBuilder::new();
    builder.add_table(&glyf).map_err(|e| err(&e))?;
    builder.add_table(&loca).map_err(|e| err(&e))?;
    builder.add_table(&head).map_err(|e| err(&e))?;
    builder.add_table(&hhea).map_err(|e| err(&e))?;
    builder.add_table(&hmtx).map_err(|e| err(&e))?;
    builder.add_table(&maxp).map_err(|e| err(&e))?;
    builder.add_table(&post).map_err(|e| err(&e))?;
    builder.add_table(&cmap).map_err(|e| err(&e))?;
    // rebuilt above, or no longer valid with new glyphs (per-glyph caches, CFF, signature)
    const REPLACED: [&[u8; 4]; 15] = [
        b"glyf", b"loca", b"head", b"hhea", b"hmtx", b"maxp", b"post", b"cmap", b"CFF ", b"CFF2", b"VORG", b"hdmx",
        b"LTSH", b"VDMX", b"DSIG",
    ];
    for record in font.table_directory.table_records() {
        let tag = record.tag();
        if REPLACED.iter().all(|t| Tag::new(t) != tag) {
            if let Some(data) = font.table_data(tag) {
                builder.add_raw(tag, data.as_bytes().to_vec());
            }
        }
    }
    Ok(builder.build())
}
