use std::process;

pub struct Whisper;

impl Whisper{
    // pub fn extract_subtitles(path: &String) -> String {
    //     let output = process::Command::new("whisper-cli")
    //         .args([path], "-m", f")
    //         .output()
    //         .expect("Process should complete succesfully.");
    // }i

    fn get_model_installation_path() -> String {
        let mut current_working_path = std::env::current_dir().unwrap().into_string().unwrap();
        current_working_path.push_str("/models/turbo-3-large-model.bin");
        current_working_path
    }

    pub fn check_model_and_install_if_needed() {
        let current_working_path = Whisper::get_model_installation_path();

        if !std::fs::exists(&current_working_path).unwrap() {
            Whisper::install_model();    
        }
    }

    pub fn install_model() {
        let running_os = std::env::consts::OS;
        
        let model_installation_path = Whisper::get_model_installation_path();
        
        let mut current_working_path = std::env::current_dir().unwrap().into_string().unwrap();

        current_working_path.push_str("/models");

        if !std::fs::exists(&current_working_path).unwrap(){
            std::fs::create_dir(&current_working_path).unwrap();
        }

        let mut curl_command_name = "curl";

        match running_os {
            "windows" => { curl_command_name = "curl.exe";  },
            "linux" => { curl_command_name = "curl"; },
            _ => {}
        }

        println!("Installing Whisper model to: {}", model_installation_path);

        let curl_command_status = std::process::Command::new(curl_command_name)
            .args(["-L", "-o", &model_installation_path, "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin"])
            .status()
            .expect("Should download model from huggingface.");

        if !curl_command_status.success() {
            panic!("Unable to download Whisper model, thus application panicked.");
        }

        println!("Model succesfully installed at: {}", model_installation_path);
    }
}
