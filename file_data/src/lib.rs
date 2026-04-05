pub struct RichTranscriptionTimeMarkedDataEntry {
    pub segment_type: Option<String>,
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

