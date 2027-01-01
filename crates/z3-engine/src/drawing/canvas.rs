//! A [`Screen`] that is plain data, for a renderer to draw from.

use crate::drawing::reach::Spot;
use crate::drawing::screen::{
    COLORS, CelList, Layer, LayerMap, LineEffect, PICTURE_WORDS, Screen, View,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Canvas {
    pub pictures: Box<[u16; PICTURE_WORDS]>,
    pub colors: [u16; COLORS],
    /// Lists of characters' pictures, the first in front.
    pub cels: Vec<CelList>,
    /// Exact places of the pictures in each list, where they are known.
    pub spots: Vec<Vec<Option<Spot>>>,
    /// Maps of the front, back and text layers.
    pub maps: [LayerMap; 3],
    pub view: View,
}

impl Default for Canvas {
    fn default() -> Self {
        let pictures = vec![0; PICTURE_WORDS].into_boxed_slice();
        Self {
            pictures: pictures.try_into().expect("exactly one store"),
            colors: [0; COLORS],
            cels: vec![[0; 0x110]],
            spots: Vec::new(),
            maps: [LayerMap::small(0); 3],
            view: View {
                brightness: 0x80,
                ..View::default()
            },
        }
    }
}

impl Screen for Canvas {
    fn pictures(&self) -> &[u16; PICTURE_WORDS] {
        &self.pictures
    }

    fn pictures_mut(&mut self) -> &mut [u16; PICTURE_WORDS] {
        &mut self.pictures
    }

    fn set_layer_map(&mut self, layer: Layer, map: LayerMap) {
        self.maps[layer as usize] = map;
    }

    fn set_colors(&mut self, colors: &[u16; COLORS]) {
        self.colors = *colors;
    }

    fn set_cels(&mut self, first: &CelList, others: Vec<CelList>) {
        self.cels.clear();
        self.cels.push(*first);
        self.cels.extend(others);
        self.spots.clear();
    }

    fn place_cels(&mut self, spots: Vec<Vec<Option<Spot>>>) {
        self.spots = spots;
    }

    fn show(&mut self, view: &View) {
        self.view = *view;
    }

    /// Text tiles always start at the same place when a picture is drawn.
    fn reset_text_pictures(&mut self) {}

    /// Whoever draws from a canvas has to follow the effects itself.
    fn set_line_effect(&mut self, _effect: LineEffect) {}
}
