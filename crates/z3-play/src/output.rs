//! The picture in the window, as it is or through a shader.

use std::error::Error;
use std::path::Path;

use z3_host::{Renderer, WgpuRenderer, Window};

use crate::settings::Picture;

pub enum Output<'window> {
    Plain(Renderer),
    Shader(Box<WgpuRenderer<'window>>, &'window Window),
}

impl<'window> Output<'window> {
    pub fn new(
        window: &'window Window,
        (width, height): (usize, usize),
        settings: &Picture,
    ) -> Result<Self, Box<dyn Error>> {
        let &Picture {
            smooth, keep_shape, ..
        } = settings;
        if !settings.shader.is_empty() {
            let shader = Some(Path::new(&settings.shader));
            let renderer = WgpuRenderer::new(window, keep_shape, smooth, shader)?;
            return Ok(Self::Shader(Box::new(renderer), window));
        }
        let size = (width as i32, height as i32);
        let renderer =
            |software| Renderer::new(window, size.0, size.1, software, keep_shape, smooth, 1);
        Ok(Self::Plain(renderer(false).or_else(|_| renderer(true))?))
    }

    /// Shows a picture in the middle of one of this size.
    pub fn show(
        &mut self,
        (width, height): (usize, usize),
        shown: usize,
        dots: &[[u8; 3]],
    ) -> Result<(), z3_host::Error> {
        let fill = |pixels: &mut [u8], pitch: usize| {
            pixels.fill(0);
            let left = width.saturating_sub(shown) / 2;
            for (row, line) in dots.chunks_exact(shown).take(height).enumerate() {
                let start = row * pitch + left * 4;
                let row = pixels[start..].as_chunks_mut::<4>().0;
                for (pixel, &[red, green, blue]) in row.iter_mut().zip(line).take(width) {
                    *pixel = [blue, green, red, 255];
                }
            }
        };
        match self {
            Self::Plain(renderer) => {
                let mut target = renderer.begin_draw(width as i32, height as i32)?;
                let pitch = target.pitch();
                fill(target.pixels_mut(), pitch);
                target.present()
            }
            Self::Shader(renderer, window) => {
                let pitch = renderer.begin_draw(width as u32, height as u32);
                fill(renderer.pixels_mut(), pitch);
                renderer.present(window)
            }
        }
    }

    /// Shows the last picture darker.
    pub fn dim(&mut self) -> Result<(), z3_host::Error> {
        match self {
            Self::Plain(renderer) => renderer.present_dimmed(),
            Self::Shader(renderer, window) => renderer.present_dimmed(window),
        }
    }
}
