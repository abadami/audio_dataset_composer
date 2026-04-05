use crate::FileDataEntry;

pub struct RichTranscriptionTimeMarkedDataEntry {
    pub segment_type: String,
    pub file_id: String,
    pub channel_id: Option<u8>,
    pub turn_onset: f64,
    pub turn_duration: f64,
    pub orthography_field: Option<String>,
    pub speaker_type: Option<String>,
    pub speaker_name: Option<String>,
    pub confidence_score: Option<f64>,
    pub signal_lookahead_time: Option<f64>,

    pub audio_file_id: String,
}

impl RichTranscriptionTimeMarkedDataEntry {
    pub fn from_entry_line(line: &str) -> RichTranscriptionTimeMarkedDataEntry {
        let mut entry = RichTranscriptionTimeMarkedDataEntry {
            segment_type: "".to_string(),
            file_id: "".to_string(),
            channel_id: None,
            turn_onset: 0.0,
            turn_duration: 0.0,
            orthography_field: None,
            speaker_type: None,
            speaker_name: None,
            confidence_score: None,
            signal_lookahead_time: None,
            audio_file_id: "".to_string(),
        };

        let mut line_splits = line.split(" ");

        entry.segment_type = line_splits.next().unwrap_or_default().to_string();
        entry.file_id = line_splits.next().unwrap_or_default().to_owned();
        entry.channel_id = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.parse::<u8>().unwrap_or_default()),
            None => None,
        };
        entry.turn_onset = match line_splits.next() {
            Some(s) => s.parse::<f64>().unwrap_or_default(),
            None => 0.0,
        };
        entry.turn_duration = match line_splits.next() {
            Some(s) => s.parse::<f64>().unwrap_or_default(),
            None => 0.0,
        };
        entry.orthography_field = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.to_owned()),
            None => None,
        };
        entry.speaker_type = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.to_owned()),
            None => None,
        };
        entry.speaker_name = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.to_owned()),
            None => None,
        };
        entry.confidence_score = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.parse::<f64>().unwrap_or_default()),
            None => None,
        };
        entry.signal_lookahead_time = match line_splits.next() {
            Some("<NA>") => None,
            Some(s) => Some(s.parse::<f64>().unwrap_or_default()),
            None => None,
        };

        entry
    }
}

impl FileDataEntry for RichTranscriptionTimeMarkedDataEntry {
    fn get_entry_string(self) -> String {
        let mut entry_string = String::new();

        let channel_id = match self.channel_id {
            Some(c) => c.to_string(),
            None => "<NA>".to_string(),
        };
        let orthography_field = self.orthography_field.unwrap_or_else(|| "<NA>".to_string());
        let speaker_type = self.speaker_type.unwrap_or_else(|| "<NA>".to_string());
        let speaker_name = self.speaker_name.unwrap_or_else(|| "<NA>".to_string());
        let confidence_score = match self.confidence_score {
            Some(c) => c.to_string(),
            None => "<NA>".to_string()
        };
        let signal_lookahead_time = match self.signal_lookahead_time {
            Some(c) => c.to_string(),
            None => "<NA>".to_string()
        };

        entry_string.push_str(&format!("{} ", self.segment_type));
        entry_string.push_str(&format!("{} ", self.file_id));
        entry_string.push_str(&format!("{} ", channel_id));
        entry_string.push_str(&(format!("{:.6} ", self.turn_onset)));
        entry_string.push_str(&(format!("{:.6} ", self.turn_duration)));
        entry_string.push_str(&format!("{} ", orthography_field));
        entry_string.push_str(&format!("{} ", speaker_type));
        entry_string.push_str(&format!("{} ", speaker_name));
        entry_string.push_str(&format!("{} ", confidence_score));
        entry_string.push_str(&signal_lookahead_time);

        entry_string
    }
}

#[cfg(test)]
mod tests {
    use crate::FileDataEntry;
    use crate::rttm::RichTranscriptionTimeMarkedDataEntry;

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn entry_imports_line() {
        let line = "SPEAKER Ranma/S03E01 1 88.500000 23.710000 <NA> <NA> speech <NA> <NA>";
        let line2 = "SPEAKER TheWrongWayToUseHealingMagic/S01E01 1 2.500000 14.537531 <NA> <NA> speech <NA> <NA>";
        let line3 = "SPEAKER TheWrongWayToUseHealingMagic_S01E02 1 542.200000 40.675000 <NA> <NA> speech_over_music <NA> <NA>";

        let entry = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line);
        let entry2 = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line2);
        let entry3 = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line3);

        assert_eq!(entry.segment_type, String::from("SPEAKER"));
        assert_eq!(entry.file_id, String::from("Ranma/S03E01"));
        assert_eq!(entry.channel_id, Some(1));
        assert_eq!(entry.turn_onset, 88.5000000);
        assert_eq!(entry.turn_duration, 23.710000);
        assert_eq!(entry.orthography_field, None);
        assert_eq!(entry.speaker_type, None);
        assert_eq!(entry.speaker_name, Some(String::from("speech")));
        assert_eq!(entry.confidence_score, None);
        assert_eq!(entry.signal_lookahead_time, None);

        assert_eq!(entry2.segment_type, String::from("SPEAKER"));
        assert_eq!(entry2.file_id, String::from("TheWrongWayToUseHealingMagic/S01E01"));
        assert_eq!(entry2.channel_id, Some(1));
        assert_eq!(entry2.turn_onset, 2.500000);
        assert_eq!(entry2.turn_duration, 14.537531);
        assert_eq!(entry2.orthography_field, None);
        assert_eq!(entry2.speaker_type, None);
        assert_eq!(entry2.speaker_name, Some(String::from("speech")));
        assert_eq!(entry2.confidence_score, None);
        assert_eq!(entry2.signal_lookahead_time, None);

        assert_eq!(entry3.segment_type, String::from("SPEAKER"));
        assert_eq!(entry3.file_id, String::from("TheWrongWayToUseHealingMagic_S01E02"));
        assert_eq!(entry3.channel_id, Some(1));
        assert_eq!(entry3.turn_onset, 542.200000);
        assert_eq!(entry3.turn_duration, 40.675000);
        assert_eq!(entry3.orthography_field, None);
        assert_eq!(entry3.speaker_type, None);
        assert_eq!(entry3.speaker_name, Some(String::from("speech_over_music")));
        assert_eq!(entry3.confidence_score, None);
        assert_eq!(entry3.signal_lookahead_time, None);
    }

    #[test]
    fn entry_exports_line() {
        let line = "SPEAKER Ranma/S03E01 1 88.500000 23.710000 <NA> <NA> speech <NA> <NA>";
        let line2 = "SPEAKER TheWrongWayToUseHealingMagic/S01E01 1 2.500000 14.537531 <NA> <NA> speech <NA> <NA>";
        let line3 = "SPEAKER TheWrongWayToUseHealingMagic_S01E02 1 542.200000 40.675000 <NA> <NA> speech_over_music <NA> <NA>";

        let entry = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line);
        let entry2 = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line2);
        let entry3 = RichTranscriptionTimeMarkedDataEntry::from_entry_line(line3);

        let test_line = entry.get_entry_string();
        let test_line2 = entry2.get_entry_string();
        let test_line3 = entry3.get_entry_string();

        assert_eq!(test_line, line);
        assert_eq!(test_line2, line2);
        assert_eq!(test_line3, line3);
    }
}