# Binance Futures IC Scanner

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg)
![Binance](https://img.shields.io/badge/API-Binance_Futures-FCD535.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

A high-performance, Rust-based cryptocurrency scanner designed for **Binance Perpetual Futures**. It detects specific Price Action patterns known as **Bullish & Bearish Indecision Candles (IC)** combined with volume validation logic.

---

## 🇺🇸 English

### 🚀 Features

- **Fast & Async:** Built with Rust `tokio` for non-blocking API requests.
- **Volume Filter:** Filters out weak setups by enforcing strict volume rules.
- **No API Keys Needed:** Uses public Binance Futures data endpoints.
- **Configurable:** Easily adjust timeframes (e.g., 4h, 15m) and lookback periods.

## 🇹🇷 Türkçe

Binance Vadeli İşlemler (Perpetual Futures) piyasası için geliştirilmiş, Rust tabanlı yüksek performanslı bir tarama aracıdır. Bullish (Yükseliş) ve Bearish (Düşüş) Kararsızlık Mumu (Indecision Candle) formasyonlarını, özel hacim kuralları ile birleştirerek tespit eder.

### 🚀 Özellikler

- **Hızlı ve Asenkron:** tokio kütüphanesi ile Binance API'sine asenkron istekler atar, çok hızlıdır.

- **Hacim Filtresi:** Sıkı hacim kurallarını uygulayarak zayıf kurulumları filtreler.

- **API Anahtarı Gerekmez:** Herkese açık verileri kullanır, güvenlidir.

- **Özelleştirilebilir:** TIMEFRAME (örn: 15dk, 1s) ve Geriye Dönük Tarama sayısı ayarlanabilir.