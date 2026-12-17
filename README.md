<p align="center"><img width="307" height="63" src="https://raw.githubusercontent.com/hypersender/hypersender-laravel-rust/main/art/hy.svg" alt="Hypersender Logo"></p>

<p align="center">
<a href="https://github.com/hypersender/hypersender-laravel-rust/actions/workflows/ci.yml"><img src="https://github.com/hypersender/hypersender-laravel-rust/actions/workflows/ci.yml/badge.svg" alt="Build Status"></a>
<a href="https://crates.io/crates/hypersender-laravel-rust"><img src="https://img.shields.io/crates/v/hypersender-laravel-rust" alt="Latest Stable Version"></a>
<a href="https://crates.io/crates/hypersender-laravel-rust"><img src="https://img.shields.io/crates/d/hypersender-laravel-rust" alt="Total Downloads"></a>
<a href="https://docs.rs/hypersender-laravel-rust"><img src="https://img.shields.io/docsrs/hypersender-laravel-rust" alt="docs.rs"></a>
<a href="https://github.com/hypersender/hypersender-laravel-rust/blob/main/LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-brightgreen.svg" alt="License"></a>
</p>

# Introduction

The official [Laravel Rust](https://laravel.com/rust) package for the [Hypersender](https://hypersender.com/en) WhatsApp API, SMS API, and OTP API. Send WhatsApp messages from your own number, send SMS from your Android phone, verify users with one-time codes, and receive webhooks as Laravel events.

For a complete walkthrough, read [Laravel Rust WhatsApp: Send Messages With One Package](https://hypersender.com/en/blog/laravel-rust-whatsapp).

# Installation

You can install the package with Cargo (Rust 1.99+):

```bash
cargo add hypersender-laravel-rust
```

Register the service provider in `src/app.rs`, then set `HYPERSENDER_WHATSAPP_API_KEY` and `HYPERSENDER_WHATSAPP_INSTANCE_ID` in `.env`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(hypersender_laravel_rust::HypersenderServiceProvider);
    })
```

```rust
use hypersender_laravel_rust::Whatsapp;
use laravel::container::Inject;

pub async fn send(whatsapp: Inject<Whatsapp>) -> laravel::Result<String> {
    whatsapp.send_text("201234567890@c.us", "Hello from Laravel Rust!").await?;

    Ok("Sent".into())
}
```

# Official Documentation

You can find the official documentation at [Hypersender Laravel Rust Documentation](https://docs.hypersender.com/v2/packages-and-sdks/laravel-rust/installation), and the API reference on [docs.rs](https://docs.rs/hypersender-laravel-rust).

## Resources

- [WhatsApp OTP API](https://hypersender.com/en/uses/whatsapp-otp) — send and verify one-time passcodes over WhatsApp
- [All Hypersender SDKs](https://hypersender.com/en/sdks) — Rust, Laravel, Node.js, Python, and Go
- [Pricing](https://hypersender.com/en/whatsapp-api-pricing) — flat monthly rate per number, unlimited messages

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security Vulnerabilities

Please review [our security policy](../../security/policy) on how to report security vulnerabilities.

## Credits

-   [Hypersender](https://github.com/hypersender)
-   [All Contributors](../../contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
