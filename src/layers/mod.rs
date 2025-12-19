pub mod config;
pub mod activation;
pub mod convolutional;
pub mod dense;

pub use activation::ActivationLayer;
pub use convolutional::ConvolutionalLayer;
pub use dense::DenseLayer;

pub trait Layer {
    fn forward(&self, input: &[f32]) -> Vec<f32>;
    fn backward(&self, output_grad: &[f32]) -> Vec<f32>;
}
