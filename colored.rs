#[derive(Debug, Clone, Copy)]
pub struct RGB {
    r: u8,
    g: u8,
    b: u8,
}

impl RGB {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}


pub fn linear_gradient(w: u32, h: u32, colors: Vec<(RGB, f32)>, deg : u8) -> Vec<Vec<RGB>> {
    if colors.len() < 2 { return vec![]; }

    let mut gradient = Vec::new();

    let angle_rad = deg as f32 * std::f32::consts::PI / 180.0;
    let dx = angle_rad.cos();
    let dy = angle_rad.sin();

    let max_dist = max(vec![
        abs(w as f32 * dx + h as f32 * dy),
        abs(w as f32 * dx - h as f32 * dy),
        abs(-(w as f32) * dx + h as f32 * dy),
        abs(w as f32 * dx - h as f32 * dy)
    ]);

    let center_x = w as f32 / 2.0;
    let center_y = h as f32 / 2.0;

    for y in 0..h {
        let mut row = Vec::new();
        for x in 0..w {
            let x_center = x as f32 - center_x;
            let y_center = y as f32 - center_y;
            let mut proj = (x_center * dx + y_center * dy) / max_dist;
        
            proj = (proj + 1.0) / 2.0;
            proj = clamp(proj, 0.0, 1.0);

            let mut i = 0;
            while i < colors.len() - 1 {
                if proj >= colors[i].1 && proj <= colors[i+1].1 {
                    break;
                }
                i += 1;
            }

            if i >= colors.len() - 1 {
                if proj <= colors[colors.len() - 1].1 {
                    row.push(colors[colors.len() - 1].0);
                } else {
                    row.push(colors[colors.len() + 1].0);
                }
                continue;
            }

            let factor = (proj - colors[i].1) / (colors[i+1].1 - colors[i].1);
            let rgb = RGB::new(
                (colors[i].0.r as f32 + factor * (colors[i+1].0.r as f32 - colors[i].0.r as f32)) as u8,
                (colors[i].0.g as f32 + factor * (colors[i+1].0.g as f32 - colors[i].0.g as f32)) as u8,
                (colors[i].0.b as f32 + factor * (colors[i+1].0.b as f32 - colors[i].0.b as f32)) as u8
            );
            row.push(rgb);
        }
        gradient.push(row);
    }

    gradient
}

pub fn __linear_gradient__(start: RGB, end: RGB, steps: u8) -> Vec<RGB> {
    let mut gradient = Vec::new();
    for i in 0..=steps {
        let r = (start.r as f32 * (steps - i) as f32 + end.r as f32 * i as f32) / steps as f32;
        let g = (start.g as f32 * (steps - i) as f32 + end.g as f32 * i as f32) / steps as f32;
        let b = (start.b as f32 * (steps - i) as f32 + end.b as f32 * i as f32) / steps as f32;
        gradient.push(RGB::new(r as u8, g as u8, b as u8));
    }
    gradient
}
pub fn __linear_gradient_2D__(start: RGB, end: RGB, w: u8, h: u8, deg : u8) -> Vec<Vec<RGB>> {
    let mut gradient = Vec::new();

    let angle_rad = deg as f32 * std::f32::consts::PI / 180.0;
    let dx = angle_rad.cos();
    let dy = angle_rad.sin();

    let max_dist = max(vec![
        abs(w as f32 * dx + h as f32 * dy),
        abs(w as f32 * dx - h as f32 * dy),
        abs(-(w as f32) * dx + h as f32 * dy),
        abs(w as f32 * dx - h as f32 * dy)
    ]);

    let center_x = w as f32 / 2.0;
    let center_y = h as f32 / 2.0;

    for i in 0..h {
        let mut row = Vec::new();
        for j in 0..w {
            let x_center = j as f32 - center_x;
            let y_center = i as f32 - center_y;
            let mut proj = (x_center * dx + y_center * dy) / max_dist;
        
            proj = (proj + 1.0) / 2.0;
            proj = clamp(proj, 0.0, 1.0);

            let rgb = RGB::new(
                (start.r as f32 * (1.0 - proj) + end.r as f32 * proj) as u8,
                (start.g as f32 * (1.0 - proj) + end.g as f32 * proj) as u8,
                (start.b as f32 * (1.0 - proj) + end.b as f32 * proj) as u8
            );
            row.push(rgb);
        }
        gradient.push(row);
    }

    gradient
}

fn abs(x: f32) -> f32 {
    if x < 0.0 {
        -x
    } else {
        x
    }
}
fn max(x: Vec<f32>) -> f32 {
    x.iter().fold(std::f32::NEG_INFINITY, |acc, &x| if x > acc { x } else { acc })
}
fn clamp(x: f32, min_val: f32, max_val: f32) -> f32 {
    if x < min_val {
        min_val
    } else if x > max_val {
        max_val
    } else {
        x
    }
}