pub mod rttm;

pub trait FileDataEntry {
    fn get_entry_string(self) -> String;
}