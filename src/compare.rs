
pub struct Compare {
}

impl Compare {
    pub fn do_compare(files: Vec<String>) -> bool {
        return files.len > 2;
    }
}