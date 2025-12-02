use reqwest::Client;
use serde::Deserialize;
use std::error::Error;

// ==========================================
// AYARLAR
// ==========================================
const TIMEFRAME: &str = "5m"; // Zaman dilimi
const LOOKBACK_SEARCH: usize = 8; // Geriye dönük taranacak mum sayısı 
const BASE_URL: &str = "https://fapi.binance.com";

fn get_target_coins() -> Vec<&'static str> {
    vec![
        "BTC", "ETH", "SUI", "SOL", "AAVE", "AVAX", "1000PEPE", "WIF", "TRUMP", "DOGE", "XRP",
        "BNB", "LINK", "NEAR", "ENA",
    ]
}
// ==========================================

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct KlineRaw(
    i64,
    String,
    String,
    String,
    String,
    String,
    i64,
    String,
    i64,
    String,
    String,
    String,
);

#[derive(Debug, Clone)]
#[allow(dead_code)]
struct Candle {
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
    is_green: bool,
    is_red: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = Client::new();
    let coins = get_target_coins();

    println!("=================================================");
    println!("TARAMA BAŞLATILIYOR... (Sadece Sonuçlar)");
    println!("Zaman Dilimi: {}", TIMEFRAME);
    println!("Geriye Bakış: {} mum", LOOKBACK_SEARCH);
    println!("=================================================\n");

    for coin in coins {
        let symbol = format!("{}USDT", coin);

        match fetch_klines(&client, &symbol).await {
            Ok(candles) => {
                if candles.len() < 3 + LOOKBACK_SEARCH {
                    continue;
                }

                let len = candles.len();

                // Geriye dönük tarama
                for i in 0..LOOKBACK_SEARCH {
                    // i = 0 -> En son kapanan mum (0 mum önce)
                    // i = 1 -> Bir önceki mum (1 mum önce)

                    if len - 1 - i < 2 {
                        break;
                    }

                    let idx_3 = len - 1 - i;
                    let idx_2 = len - 2 - i;
                    let idx_1 = len - 3 - i;

                    let c3 = &candles[idx_3];
                    let c2 = &candles[idx_2];
                    let c1 = &candles[idx_1];

                    // BULLISH KONTROLÜ
                    if check_bullish(c1, c2, c3) {
                        println!("✅ BULUNDU: {} - BULLISH IC", symbol);
                        println!("   Durum: {} mum önce", i);
                        println!("   Fiyat: {}", c3.close);
                        println!("   -----------------------------");
                    }

                    // BEARISH KONTROLÜ
                    if check_bearish(c1, c2, c3) {
                        println!("🔻 BULUNDU: {} - BEARISH IC", symbol);
                        println!("   Durum: {} mum önce", i);
                        println!("   Fiyat: {}", c3.close);
                        println!("   -----------------------------");
                    }
                }
            }
            Err(_) => {
                eprintln!("Hata: {} verisi çekilemedi.", symbol);
            }
        }
    }

    println!("\nTarama Tamamlandı.");
    Ok(())
}

async fn fetch_klines(client: &Client, symbol: &str) -> Result<Vec<Candle>, Box<dyn Error>> {
    let url = format!("{}/fapi/v1/klines", BASE_URL);
    let limit = LOOKBACK_SEARCH + 50;

    let params = [
        ("symbol", symbol),
        ("interval", TIMEFRAME),
        ("limit", &limit.to_string()),
    ];

    let response = client.get(&url).query(&params).send().await?;

    if !response.status().is_success() {
        return Err("API Hatası".into());
    }

    let raw_klines: Vec<KlineRaw> = response.json().await?;

    let candles: Vec<Candle> = raw_klines
        .into_iter()
        .map(|k| {
            let open: f64 = k.1.parse().unwrap_or(0.0);
            let close: f64 = k.4.parse().unwrap_or(0.0);

            Candle {
                high: k.2.parse().unwrap_or(0.0),
                low: k.3.parse().unwrap_or(0.0),
                close,
                volume: k.5.parse().unwrap_or(0.0),
                is_green: close > open,
                is_red: close < open,
            }
        })
        .collect();

    Ok(candles)
}

// ------------------------------------------------------------------
// MANTIK FONKSİYONLARI
// ------------------------------------------------------------------

fn check_bullish(c1: &Candle, c2: &Candle, c3: &Candle) -> bool {
    let cond1 = c1.is_green && c3.is_green;
    let cond2 = c2.is_red;
    let cond3 = c2.high > c1.high || c2.low < c1.low;
    let cond4 = c3.high > c2.high;
    let cond5 = c1.volume > c3.volume && c2.volume < c3.volume;

    cond1 && cond2 && cond3 && cond4 && cond5
}

fn check_bearish(c1: &Candle, c2: &Candle, c3: &Candle) -> bool {
    let cond1 = c1.is_red && c3.is_red;
    let cond2 = c2.is_green;
    let cond3 = c2.high > c1.high || c2.low < c1.low;
    let cond4 = c3.low < c2.low;
    let cond5 = c1.volume > c3.volume && c2.volume < c3.volume;

    cond1 && cond2 && cond3 && cond4 && cond5
}
