// #![allow(dead_code)]

use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_text_mut;
use imageproc::rect::Rect;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rusttype::{Font, Scale, point};

use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader},
};

struct Config {
    square_size: Option<u32>,
    padding: Padding,
    seed: Option<String>,
    line_width: u32,
    input_image: Option<String>,
    input_text_file: String,
    output_image: String,
    color_line: Rgba<u8>,
    color_text: Rgba<u8>,
}

enum Padding {
    Auto(),
    AutoCenter(),
    AutoBottom(),
    Fixed(i32, i32),
    FixedVertical(i32),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config: Config = Config {
        square_size: Some(800),
        padding: Padding::FixedVertical(400),
        seed: None, //Some("deadbeef".to_owned())
        line_width: 5,
        input_image: Some("input.png".to_owned()),
        input_text_file: "input.txt".to_owned(),
        output_image: "output.png".to_owned(),
        color_line: Rgba([255u8, 255u8, 255u8, 255u8]),
        color_text: Rgba([255u8, 255u8, 255u8, 255u8]),
    };

    // parse seed
    let seed_integer: u32 = match config.seed {
        Some(seed_string) => u32::from_str_radix(seed_string.as_str(), 16).unwrap(),
        None => rand::thread_rng().gen_range(0..=u32::MAX),
    };
    let mut rng = StdRng::seed_from_u64(seed_integer as u64);
    let hex = format!("{:08x}", seed_integer);
    println!("seed hex:  {}", hex);

    // laod image
    let mut img = match config.input_image {
        Some(location) => {
            if std::path::Path::new(location.as_str()).exists() {
                image::open("input.png")?.to_rgba8()
            } else {
                RgbaImage::from_pixel(1000, 1000, Rgba([255, 255, 255, 255]))
            }
        }
        None => RgbaImage::from_pixel(1000, 1000, Rgba([255, 255, 255, 255])),
    };

    // load strings
    let file = File::open(config.input_text_file.as_str()).unwrap();
    let reader = BufReader::new(file);

    let mut string_set = BTreeSet::new();
    for line in reader.lines() {
        let line = line?;
        if !line.is_empty() {
            string_set.insert(line);
        }
    }

    if string_set.iter().count() < 24 {
        panic!("Set is below 24 ({})", string_set.iter().count())
    }

    // calculate the dims
    let (width, height) = img.dimensions();
    let max_square = width.min(height);
    let square: u32 = config.square_size.unwrap_or(max_square).min(max_square);
    let cell = (square / 5) as i32;

    let (left, top) = match config.padding {
        Padding::Auto() => {
            let left = ((width - square) / 2) as i32;
            let top = ((height - square) / 2) as i32;
            (left, top)
        }
        Padding::AutoBottom() => {
            let left = ((width - square) / 2) as i32;
            let top = ((height - square) / 2) as i32;
            let top = top * 2;
            (left, top)
        }
        Padding::AutoCenter() => {
            let left = ((width - square) / 2) as i32;
            let top = ((height - square) / 2) as i32;
            let top = top * 2 - left;
            (left, top)
        }
        Padding::Fixed(top, left) => (left, top),
        Padding::FixedVertical(top) => {
            let left = ((width - square) / 2) as i32;
            (left, top)
        }
    };

    // making lines
    if config.line_width != 0 {
        use imageproc::drawing::draw_filled_rect_mut;

        let half = (config.line_width as i32) / 2;

        // vertical line
        for i in 0..=5 {
            let x_center = left + i * cell;
            let mut x = x_center - half;
            // clamp so rectangle stays within image bounds
            x = x.max(0).min((width as i32) - config.line_width as i32);
            let additional_size = config.line_width as i32;
            draw_filled_rect_mut(
                &mut img,
                Rect::at(x, top - additional_size / 2)
                    .of_size(config.line_width, square + config.line_width),
                config.color_line,
            );
        }

        // horizontal line
        for j in 0..=5 {
            let y_center = top + j * cell;
            let mut y = y_center - half;
            y = y.max(0).min((height as i32) - config.line_width as i32);
            draw_filled_rect_mut(
                &mut img,
                Rect::at(left, y).of_size(square, config.line_width),
                config.color_line,
            );
        }
    };

    // print text
    let font_data = std::fs::read("fonts/MinecraftTen.ttf")
        .map_err(|e| format!("Failed to read font file at fonts/MinecraftTen.ttf: {}", e))?;
    let font = Font::try_from_vec(font_data).ok_or("Error loading font data")?;

    draw_text_mut(
        &mut img,
        config.color_text,
        10,
        (height as i32) - 10 - 30,
        Scale { x: 30.0, y: 30.0 },
        &font,
        format!("ID: #{}", hex).as_str(),
    );

    for row in 0..5 {
        for col in 0..5 {
            let padding = 8;
            let max_w = cell - padding * 2;
            let max_h = cell - padding * 2;

            let base_scale = Scale::uniform(24.0);
            let line_gap = 4;

            // yoink text
            let size = string_set.len();
            let index = rng.gen_range(0..size);

            let text = string_set.iter().nth(index).unwrap().clone();
            string_set.remove(&text);

            // spread text into multiple lines
            let mut lines = Vec::new();
            let mut current = String::new();

            for word in text.split_whitespace() {
                let test = if current.is_empty() {
                    word.to_string()
                } else {
                    format!("{} {}", current, word)
                };

                let (w, _) = text_size(&font, base_scale, &test);

                if w as u32 <= max_w as u32 {
                    current = test;
                } else {
                    if !current.is_empty() {
                        lines.push(current);
                    }
                    current = word.to_string();
                }
            }

            if !current.is_empty() {
                lines.push(current);
            }

            // make it bigger
            let mut block_w = 0;
            for line in &lines {
                let (w, _) = text_size(&font, base_scale, line);
                block_w = block_w.max(w as i32);
            }

            let line_height = base_scale.y as i32 + line_gap;
            let block_h = line_height * lines.len() as i32;

            let scale_w = max_w as f32 / block_w as f32;
            let scale_h = max_h as f32 / block_h as f32;
            let scale_factor = scale_w.min(scale_h);

            // chastize it
            let scale_factor = scale_factor.clamp(0.25, 3.0);

            let font_scale = Scale::uniform(base_scale.x * scale_factor);
            let line_height = font_scale.y as i32 + line_gap;

            let center_x = left + col * cell + cell / 2;
            let center_y = top + row * cell + cell / 2;

            // make it vertically centered
            let total_h = line_height * lines.len() as i32;
            let mut y: i32 = center_y - total_h / 2;

            // draw
            for line in lines {
                let (text_width, _) = text_size(&font, font_scale, &line);
                let x = center_x - text_width as i32 / 2;

                draw_text_mut(&mut img, config.color_text, x, y, font_scale, &font, &line);

                y += line_height;
            }
        }
    }

    img.save(&config.output_image)?;
    println!("Saved {}", &config.output_image);
    Ok(())
}

fn text_size(font: &Font, scale: Scale, text: &str) -> (u32, u32) {
    // compute width from glyph bounding boxes
    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    for g in font.layout(text, scale, point(0.0, 0.0)) {
        if let Some(bb) = g.pixel_bounding_box() {
            min_x = min_x.min(bb.min.x);
            max_x = max_x.max(bb.max.x);
        }
    }
    let width = if min_x == i32::MAX {
        0
    } else {
        (max_x - min_x) as u32
    };

    // height from vmetrics (ascent - descent)
    let v = font.v_metrics(scale);
    let height = (v.ascent - v.descent).ceil() as u32;

    (width, height)
}
