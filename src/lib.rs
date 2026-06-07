pub mod sleep {
    use std::io;

    pub fn sleep(time: u64, dw: &str) -> Result<(), io::Error> {
        match dw {
            "ms" => std::thread::sleep(std::time::Duration::from_millis(time)),
            "s" => std::thread::sleep(std::time::Duration::from_secs(time)),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "参数错误, sleep(时间, 单位(s/ms))",
                ))
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_s() {
        sleep::sleep(1, "s").unwrap();
    }

    #[test]
    fn sleep_ms() {
        sleep::sleep(100, "ms").unwrap();
    }
}
