use log::LevelFilter;
use std::fs::OpenOptions;
use std::path::PathBuf;

pub fn init_logger() -> Result<(), Box<dyn std::error::Error>> {
  let log_dir = PathBuf::from("./logs");
  std::fs::create_dir_all(&log_dir)?;

  let log_file = log_dir.join("foggy_cloud.log");
  let file = OpenOptions::new()
    .create(true)
    .append(true)
    .open(&log_file)?;

  eprintln!("[logger.rs:{}] Initializing logger | log_file={:?}", line!(), log_file);

  env_logger::Builder::new()
    .target(env_logger::Target::Pipe(Box::new(file)))
    .format_timestamp_secs()
    .filter_level(LevelFilter::Info)
    .try_init()?;

  log::info!("[logger.rs:{}] Logger initialized | level=INFO | file={:?}", line!(), log_file);
  Ok(())
}
