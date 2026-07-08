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
                ));
            }
        }
        Ok(())
    }
}

pub mod api {
    use reqwest::blocking::Client;
    use std::io;

    pub struct Api {
        pub url: String,
    }

    impl Api {
        pub fn url(s: &str) -> Result<Self, io::Error> {
            let url = s.to_string();
            if !url.contains("http") {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "不符合url标准"));
            }
            Ok(Api { url })
        }

        pub fn get(&self) -> Result<String, reqwest::Error> {
            let client = Client::new();
            let res = client.get(&self.url).send()?;
            let text = res.text()?;
            Ok(text)
        }
    }

    pub mod uapis {
        use crate::api::Api;
        use serde::Deserialize;

        #[derive(Deserialize)]
        struct SayingResponse {
            text: String,
        }

        pub fn yi() -> Result<String, Box<dyn std::error::Error>> {
            let api = Api::url("https://uapis.cn/api/v1/saying")?;
            let json = api.get()?;
            let resp: SayingResponse = serde_json::from_str(&json)?;
            Ok(resp.text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::uapis;

    #[test]
    fn sleep_s() {
        sleep::sleep(1, "s").unwrap();
    }

    #[test]
    fn sleep_ms() {
        sleep::sleep(100, "ms").unwrap();
    }

    #[test]
    fn api_url() {
        let url = api::Api::url("https://uapis.cn/api/v1/saying").unwrap();
        let re = url.get().unwrap();
        println!("api_url: {}", re);
    }

    #[test]
    fn api_yi() {
        let re = uapis::yi().unwrap();
        println!("api_yi: {}", re);
    }
}
