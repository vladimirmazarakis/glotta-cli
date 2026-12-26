pub struct FSHelper;

impl FSHelper{
    pub fn delete_file_if_exists(path: &String) -> bool{
        let file_already_exists = std::fs::exists(path).unwrap();

        if file_already_exists {
            std::fs::remove_file(path);
            return true;
        }

        false
    }
}
