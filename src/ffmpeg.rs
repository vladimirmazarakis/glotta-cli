use std::process;
use serde_json::{self, Value};
use serde::{Serialize, Deserialize};
use crate::fs_helper::FSHelper;

pub struct FFMpeg;

#[derive(Serialize, Deserialize)]
struct ShowStreamsResult{
    pub streams: Vec<Stream>
}

#[derive(Serialize, Deserialize)]
struct Stream{
    pub codec_type: String,
    pub codec_name: String
}

impl FFMpeg{

    // Tries to retrieve audio codec from the audio stream of the video file.
    pub fn find_audio_codec(path: &String) -> String{
        let output= process::Command::new("ffprobe")
        .args([path, "-of", "json", "-show_streams", "-v", "quiet"])
        .output()
        .expect("Process should complete succesfully and return json.");

        let result = String::from_utf8_lossy(&output.stdout);
        
        if result == "" || !result.contains("streams"){
            return String::new();
        }

        

        let show_streams_result: ShowStreamsResult = serde_json::from_str(&result).expect("Should parse to json.");

        if show_streams_result.streams.len() == 0{
            panic!("Provided video file had 0 streams.");
        }

        let mut codec_name: String = String::new();

        for stream in show_streams_result.streams{
            if stream.codec_type == "audio"{
                codec_name = stream.codec_name;
                break;
            }
        }

        return codec_name;
    }
    
    // Extracts the audio stream from the video file and saves it into an audio file in the same
    // directory and same name but different extension. Deleting the file afterwards is not a
    // responsibility of this function.
    pub fn save_audio_from_file(path: &String) -> Result<String, String>{
        let audio_codec = FFMpeg::find_audio_codec(path);

        if audio_codec == ""{
            return Err(String::from("Could not retrieve audio codec in order to extract audio from video. Make sure the file provided is a video file."));
        }

        if audio_codec != "mp3"{
            return Ok(FFMpeg::recode_audio_file_to_mp3(path).unwrap());
        }

        let mut audio_output_path = path.clone();
        audio_output_path.push_str(".mp3");

        FSHelper::delete_file_if_exists(&audio_output_path);        
        
        let command_status = process::Command::new("ffmpeg")
            .args(["-i", path, "-vn", "-acodec", "copy", &audio_output_path, "-v", "quiet"])
            .status()
            .expect("Process should complete succesfully.");

        if !command_status.success(){
            return Err(String::from("Extracting audio stream from the vidoe file. Went wrong. Please check your input."));
        }

        Ok(audio_output_path)
    }

    pub fn recode_audio_file_to_mp3(path: &String) -> Result<String, String>{
        let mut new_file_path = path.clone();
        new_file_path.push_str(".mp3");

        FSHelper::delete_file_if_exists(&new_file_path);

        let command_status = process::Command::new("ffmpeg")
            .args(["-i", path, "-v", "quiet", "-vn", "-b:a", "192k", &new_file_path])
            .status()
            .expect("Recoding process should complete succesfully.");

        if !command_status.success() {
            return Err(String::from("Recoding failed."));
        }

        Ok(new_file_path)
    }
}
