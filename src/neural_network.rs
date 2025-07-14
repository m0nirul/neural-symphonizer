use std::error::Error;

enum LayerError {
    InitializationFailed,
    InvalidInputSize,
    InvalidOutputSize
}

impl std::fmt::Display for LayerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            LayerError::InitializationFailed => write!(f, "Layer initialization failed"),
            LayerError::InvalidInputSize => write!(f, "Invalid input size for layer"),
            LayerError::InvalidOutputSize => write!(f, "Invalid output size for layer"),
        }
    }
}

impl std::fmt::Debug for LayerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Error for LayerError {}

pub struct Layer {
    pub input_size: usize,
    pub output_size: usize,
}

impl Layer {
    pub fn new(input_size: usize, output_size: usize) -> Result<Self, LayerError> {
        if input_size == 0 || output_size == 0 {
            return Err(LayerError::InitializationFailed);
        }
        Ok(Layer {
            input_size,
            output_size,
        })
    }
    pub fn forward(&self, input: &[f32]) -> Result<Vec<f32>, LayerError> {
        if input.len() != self.input_size {
            return Err(LayerError::InvalidInputSize);
        }
        // Dummy forward pass
        Ok(vec![0.0; self.output_size])
    }
}