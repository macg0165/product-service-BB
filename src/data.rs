use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Apple MacBook Air 13\" (M3)".to_string(),
            price: 1300.0,
            description: "Thin and lightweight 13.6-inch Liquid Retina laptop powered by the Apple M3 chip with all-day battery life and silent fanless design.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 2,
            name: "Dell XPS 15 Laptop".to_string(),
            price: 1600.0,
            description: "15.6-inch InfinityEdge display laptop with Intel Core Ultra performance, precision CNC aluminum chassis, and crisp studio-grade visuals.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 3,
            name: "ASUS ROG Zephyrus G14 Gaming Laptop".to_string(),
            price: 1450.0,
            description: "Compact 14-inch OLED gaming laptop featuring dedicated RTX graphics, high-refresh-rate display, and advanced thermal cooling.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 4,
            name: "LG 65\" C4 4K OLED Smart TV".to_string(),
            price: 1800.0,
            description: "65-inch 4K OLED Evo smart TV delivering self-lit pixels, infinite contrast, Dolby Vision, and 144Hz gaming support.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 5,
            name: "Samsung 55\" QLED 4K Smart TV".to_string(),
            price: 850.0,
            description: "55-inch Quantum Dot 4K HDR smart TV with vibrant color volume, sleek AirSlim profile, and built-in streaming apps.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 6,
            name: "Sonos Beam (Gen 2) Soundbar".to_string(),
            price: 500.0,
            description: "Compact smart soundbar with panoramic Dolby Atmos spatial audio, crisp speech enhancement, and seamless Wi-Fi streaming.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 7,
            name: "Sony WH-1000XM5 Wireless Headphones".to_string(),
            price: 400.0,
            description: "Over-ear wireless headphones with industry-leading adaptive noise cancellation, multipoint Bluetooth, and up to 30 hours of battery life.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 8,
            name: "Apple AirPods Pro (2nd Gen)".to_string(),
            price: 250.0,
            description: "Wireless noise-cancelling earbuds with H2 chip audio, Adaptive Transparency, Personalized Spatial Audio, and USB-C MagSafe charging case.".to_string(),
            image: "/placeholder.png".to_string()
        },
        Product {
            id: 9,
            name: "JBL Charge 5 Portable Bluetooth Speaker".to_string(),
            price: 180.0,
            description: "Waterproof and dustproof IP67 portable Bluetooth speaker with bold JBL Pro Sound, 20-hour playtime, and built-in powerbank.".to_string(),
            image: "/placeholder.png".to_string()
        }
    ]
}