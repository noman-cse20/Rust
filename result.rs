enum SoundData {
    Alert,
}

fn get_sound(name: &str) -> Result<SoundData, String> {
    if name == "alert" {
        Ok(SoundData::Alert)
    } else {
        Err("Unable to find sound data".to_owned())
    }
}

fn main() {
    let sound = get_sound("alert");

    match sound {
        Ok(_) => println!("Sound data located"),
        Err(e) => println!("Error: {:?}", e),
    }
}