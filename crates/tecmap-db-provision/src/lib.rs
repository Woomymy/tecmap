use chrono::{Local, TimeDelta, Timelike};
use std::{fs, time::Duration};
use tokio::{
    process::Command,
    time::{self, Instant},
};

///
/// # Errors
///
/// - `std::io::Error` - Command excution failed
///
pub async fn run_provision(binary_path: &str) -> Result<(), std::io::Error> {
    let mut run_cmd = Command::new(binary_path);

    let start = Instant::now();

    let run_status = run_cmd.status().await?;

    if run_status.success() {
        println!("Ran provision in {} seconds", start.elapsed().as_secs());
    } else {
        eprintln!(
            "DB Provision failed in {} seconds",
            start.elapsed().as_secs()
        );
    }

    Ok(())
}

/// # Errors
///
/// - `std::io::Error` - When the provision binary can't be found or executed
///
/// # Panics
///
/// - When it can't calculate local time
///
pub async fn start_provision_thread(binary_path: String) -> Result<(), std::io::Error> {
    if !(fs::exists(&binary_path)?) {
        eprintln!("Provision binary not found");
        return Ok(());
    }

    // On the start, run at least once.
    run_provision(&binary_path).await?;

    loop {
        // Wait till 03h00
        let now = Local::now();
        let mut target = now
            .with_hour(3)
            .unwrap()
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap();

        // Tomorrow at 03h00
        if now > target {
            target += TimeDelta::days(1);
        }

        let sleep_time = target - now;
        if sleep_time.num_seconds() > 0 {
            time::sleep(Duration::from_secs(
                sleep_time.num_seconds().cast_unsigned(),
            ))
            .await;
        }

        run_provision(&binary_path).await?;
    }
}
