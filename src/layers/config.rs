use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LayerConfig {
    pub name: String,
    pub parameters: LayerParameters,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LayerParameters {
    pub activation: String,
    pub weights: Vec<f32>,
    pub biases: Vec<f32>,
}

impl LayerConfig {
    pub fn new(name: &str, activation: &str, weights: Vec<f32>, biases: Vec<f32>) -> Self {
        LayerConfig {
            name: name.to_string(),
            parameters: LayerParameters {
                activation: activation.to_string(),
                weights,
                biases,
            },
        }
    }
}
