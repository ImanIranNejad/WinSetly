<div dir="rtl">

# راهنمای شروع

## امتحان‌کردن سرور (توسعه)

پیش‌نیاز: تول‌چین پایدار Rust.

</div>

```sh
git clone https://github.com/ImanIranNejad/WinSetly.git
cd winsetly
cargo run -p winsetly-server
```

<div dir="rtl">

آدرس <http://localhost:8080> را باز کنید. اگر `WINSETLY_ADMIN_PASSWORD`
تنظیم نشده باشد، سرور رمز مدیر می‌سازد و یک بار در ترمینال چاپ می‌کند.
پیکربندی با متغیرهای محیطی است:

| متغیر | پیش‌فرض | معنی |
| --- | --- | --- |
| `WINSETLY_BIND` | `0.0.0.0:8080` | آدرس گوش‌دادن |
| `WINSETLY_DATA_DIR` | `./data` | پوشه پروفایل‌ها و لاگ‌ها |
| `WINSETLY_ADMIN_USER` | `admin` | کاربر Web UI |
| `WINSETLY_ADMIN_PASSWORD` | ساخته‌شده | رمز Web UI |

تست‌ها با `cargo test` و لینت با
`cargo clippy --all-targets -- -D warnings` اجرا می‌شوند.

## نصب روی ماشین مجازی سرور لینوکس

اندازه‌ای که جواب می‌دهد: ۲ تا ۴ گیگ رم، ۱۲۰ گیگ SSD، یک کارت شبکه گیگابیت
(یا سریع‌تر). توزیع‌های پشتیبانی‌شده: Debian/Ubuntu، Fedora/RHEL، Arch،
openSUSE.

</div>

```sh
curl -fsSL https://raw.githubusercontent.com/ImanIranNejad/WinSetly/main/server/install.sh | sudo bash
```

<div dir="rtl">

نصب‌کننده کاربر `winsetly`، پوشه‌ها، سرویس systemd، dnsmasq (DHCP/TFTP) و
nginx (سرویس فایل HTTP) را آماده می‌کند. dnsmasq را خودکار شروع نمی‌کند:
اول بازه DHCP و اینترفیس شبکه‌تان را در `/etc/dnsmasq.d/winsetly.conf` تنظیم
کنید، بعد `systemctl enable --now dnsmasq`. اجرای دوباره همان دستور، گزینه
به‌روزرسانی و وضعیت می‌دهد.

تا وقتی باینری انتشار منتشر نشده، سرور را از سورس بسازید و سر جایش بگذارید:

</div>

```sh
cargo build --release -p winsetly-server
sudo install -m 0755 target/release/winsetly-server /opt/winsetly/winsetly-server
sudo systemctl restart winsetly
```

<div dir="rtl">

بعد محتوا را اضافه کنید:

- ایمیج‌های ویندوز (`install.wim`/`install.esd`) در `/srv/winsetly/images/`
- فایل‌های بوت WinPE (`wimboot`، `BCD`، `boot.sdi`، `boot.wim`) در
  `/srv/winsetly/boot/` (سازنده رسانه بوت: مرحله ۱)
- پک‌های درایور در `/srv/winsetly/drivers/` و نصب‌کننده برنامه‌ها در
  `/srv/winsetly/apps/`

## ساخت ایجنت WinPE

ایجنت برای ویندوز ساخته می‌شود و از بیلد پیش‌فرض ورک‌اسپیس کنار گذاشته شده تا
توسعه سرور سریع بماند:

</div>

```sh
rustup target add x86_64-pc-windows-msvc
cargo build -p winsetly-agent --release --target x86_64-pc-windows-msvc
```

<div dir="rtl">

از رندر نرم‌افزاری Slint استفاده می‌کند، پس در WinPE بدون GPU و بدون هیچ
ران‌تایم نصب‌شده‌ای اجرا می‌شود.

## ایمنی

نصب، دیسک پاک می‌کند. اول روی ماشین مجازی و دیسک اضافه تست کنید، بکاپ داشته
باشید و با Dry Run برنامه را قبل از اجرا پیش‌نمایش کنید.

</div>
