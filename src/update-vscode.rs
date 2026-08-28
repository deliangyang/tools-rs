use std::process::Command;


const DOWNLOAD_URL: &str = "https://code.visualstudio.com/sha/download?build=stable&os=linux-deb-x64"; 

fn main() {
    println!("Downloading VSCode from: {}", DOWNLOAD_URL);
    let filename = download_vscode();
    println!("VSCode downloaded to: {}", filename);
    kill_vscode();
    execute_install(&filename);
    restart_vscode();
}

fn kill_vscode() {
    // Placeholder for killing VSCode process and filter current pid
    println!("Killing any running VSCode instances...");
    let pid = std::process::id();
    println!("Current PID: {}", pid);

    let code_pid_list = Command::new("pgrep")
        .arg("code")
        .output()
        .expect("Failed to execute pgrep")
        .stdout;

    let code_pid_text = String::from_utf8_lossy(&code_pid_list);
    for line in code_pid_text.lines() {
        if let Ok(code_pid) = line.parse::<u32>() {
            if code_pid != pid {
                Command::new("kill")
                    .arg("-9")
                    .arg(code_pid.to_string())
                    .status()
                    .expect("Failed to kill VSCode process");
            }
        }
    }
}

fn restart_vscode() {
    // Placeholder for restarting VSCode process
    println!("Restarting VSCode...");
    Command::new("code")
        .status()
        .expect("Failed to restart VSCode");
}

fn execute_install(filename: &str) {
    // Placeholder for installation logic
    println!("Installing VSCode...");
    // Here you would add the actual installation commands
    Command::new("sudo")
        .arg("apt")
        .arg("install")
        .arg("-y")
        .arg(filename)
        .status()
        .expect("Failed to install VSCode");
    println!("VSCode installed successfully!");
}

fn download_vscode() -> String {
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("Failed to build client");

    let response = client.get(DOWNLOAD_URL)
        .send()
        .expect("Failed to request");

    let location = response.headers()
        .get("location")
        .expect("No location header")
        .to_str()
        .expect("Invalid location")
        .to_string();

    let filename = location.rsplit('/').next().unwrap_or("code.deb");
    let filepath = format!("/tmp/{}", filename);

    let mut response = reqwest::blocking::get(&location)
        .expect("Failed to download");
    let mut out = std::fs::File::create(&filepath)
        .expect("Failed to create file");
    std::io::copy(&mut response, &mut out)
        .expect("Failed to copy content");

    println!("Downloaded: {}", filename);
    filepath
}