use crate::layers::Layer;

pub struct ActivationLayer {
    pub activation_type: ActivationType,
}

impl ActivationLayer {
    pub fn new(activation_type: ActivationType) -> Self {
        Self { activation_type }
    }
}

impl Layer for ActivationLayer {
    fn forward(&self, input: &[f32]) -> Vec<f32> {
        match self.activation_type {
            ActivationType::ReLU => input.iter().map(|&x| x.max(0.0)).collect(),
            ActivationType::Sigmoid => input.iter().map(|&x| 1.0 / (1.0 + (-x).exp())).collect(),
            ActivationType::Tanh => input.iter().map(|&x| x.tanh()).collect(),
        }
    }
    fn backward(&self, output_grad: &[f32]) -> Vec<f32> {
        match self.activation_type {
            ActivationType::ReLU => output_grad.iter().map(|&g| if g > 0.0 { 1.0 } else { 0.0 }).collect(),
            ActivationType::Sigmoid => output_grad.iter().map(|&g| g * (1.0 - g)).collect(),
            ActivationType::Tanh => output_grad.iter().map(|&g| g * (1.0 - g * g)).collect(),
        }
    }
}

pub enum ActivationType {
    ReLU,
    Sigmoid,
    Tanh,
}
