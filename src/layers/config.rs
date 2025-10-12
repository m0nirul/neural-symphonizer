pub struct LayerConfig {
    pub name: String,
    pub input_size: usize,
    pub output_size: usize,
}

impl LayerConfig {
    pub fn new(name: &str, input_size: usize, output_size: usize) -> Self {
        LayerConfig {
            name: name.to_string(),
            input_size,
            output_size,
        }
    }
}
