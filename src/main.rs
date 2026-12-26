pub mod ffmpeg;
pub mod fs_helper;
pub mod whisper;

use std::fmt::Display;
use std::fs::DirEntry;
use std::io::Error;

pub enum AppParameters{
    Output,
    Languages
}

pub struct AppState{
    pub files: Vec<String>,
    pub output: String,
    pub languages: String
}

impl Display for AppState{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        
        for file in self.files.clone(){
            let _ = write!(f, "File: {}\n", file);
        }
        write!(f, "Output: {}\nLanguages: {}\n", self.output, self.languages)
    }
}

impl AppState{
    pub fn new() -> Self{
        AppState { files: Vec::<String>::new(), output: String::from(""), languages: String::from("") }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    if args.len() <= 1 {
        panic!("No arguments were passed.");
    }

    if args.iter().any(|arg| arg == "-h" || arg == "--help"){
        println!("GLOTTA CLI HELP");
        println!("[path] - First parameter is the path to the video file OR the folder containing the video files.");
        println!("Then attributes:");
        println!("-h, --help - Get help regarding the CLI tool. If provided no operation is going to be performed.");
        println!("-o, --output - Location of resulting subtitlle file. If not provided will be saved to the video file directory.");
        println!("-l, --languages - Languages to translate the subtitles to.");
        println!("They should be seperated by a comma: E.g. en,ru,gr. Or if only one simply: E.g. en.");
        println!("If not provided no translation will be applied, only original subtitles will be saved at output location.");
        return;
    }

    let mut app_state = AppState::new();

    let mut awaiting_parameter_value: Option<AppParameters> = None;

    let mut path = args[1].clone();

    let path_metadata = std::fs::metadata(&path).unwrap();

    if path_metadata.is_file(){
        app_state.files.push(path);
    }
    else if path_metadata.is_dir(){
        let read_dir_result: Vec<Result<DirEntry, Error>> = std::fs::read_dir(&path).unwrap().collect();
        if read_dir_result.len() <= 0{
            panic!("The provided directory does not contain any files.");
        }

        for entry in read_dir_result{
            let entry = entry.unwrap();
            if entry.path().is_file(){
                app_state.files.push(entry.path().into_string().unwrap());
            }
        }
    }
    else{
        panic!("Symlinks are not supported.");
    }
    
    for arg in args{
        match arg.as_str(){
            "-o" | "--output" => {
                awaiting_parameter_value = Some(AppParameters::Output);
            },
            "-l" | "--languages" => {
                awaiting_parameter_value = Some(AppParameters::Languages);
            },
            _ => {
                match awaiting_parameter_value{
                    Some(AppParameters::Output) => { app_state.output = arg },
                    Some(AppParameters::Languages) => { app_state.languages = arg }
                    None => {}
                }
            }
        }
    }

    whisper::Whisper::check_model_and_install_if_needed();

    for file in app_state.files{
        let result = ffmpeg::FFMpeg::save_audio_from_file(&file);
        // TODO: Use whisper-cli to extract transcription from audio files.
        // TODO: Later add a remote provider for FastWhisper maybe OpenAI
        // TODO: Implement translation of those subtitles to desired languages using 2 providers:
        // Ollama and Azure OpenAI provider.
        match result{
            Ok(result_string) => {
               std::fs::remove_file(&result_string);
            },
            Err(_) => {}
        }
        
    }
}
