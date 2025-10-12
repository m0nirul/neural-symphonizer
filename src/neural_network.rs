mod layers;

use crate::layers::config::LayerConfig;

pub struct NeuralNetwork {
    layers: Vec<LayerConfig>,
}

impl NeuralNetwork {
    pub fn new() -> Self {
        NeuralNetwork { layers: Vec::new() }
    }

    pub fn add_layer(&mut self, layer: LayerConfig) {
        self.layers.push(layer);
    }
}
