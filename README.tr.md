# x3Vice

[English](README.md) | **Türkçe**

DirectX 12 tabanlı oyun içi mod menüsü ve trainer: tek bir DLL ile tek bir klasör; ikisini de
mods klasörüne bırakmanız yeterli. Açık kaynak, MIT.

![x3Vice ana menüsü ve Yol Tutuşu sayfası](docs/x3vice-menu.png)

## Nedir?

**Her seçeneğin tek bir yeri var.** Her seçenek yalnızca bir sayfada bulunur; herhangi biri iki
kez görünürse bir test derlemeyi başarısız kılar.

- 10 ana giriş: Oyuncu, Görünüm, Araç, Silahlar, Işınlanma, Dünya, NPC'ler ve Ekip, Spooner,
  Kamera ve HUD, Sistem (ek olarak Ara).
- Yol Tutuşu, Koruma ve Güvenlik ve Bölge İşlemleri gibi kısa sayfalar.
- Sade etiketler: "Ölümsüzlük", "Yol Tutuşu", "Onar ve Yıka".

**Kendine özgü görünüm.**

- İki köşesi kesik düz siyah panel, mavi vurgulu kenarlar ve eğik bir seçim çubuğu.
- Başlıklar ve etiketler için Chakra Petch, satırlar için Barlow. İkisi de DLL'e gömülüdür.
- Yuvarlatılmış köşe, renk geçişi, gölge veya başlık görseli yok.
- 16:9'dan geniş ekranlarda menü biçimini korur; esnetilmez, ortalanır.

**Varsayılanlar.** Menü açıkken oyun girdisi oyuna iletilir; bir metin alanına yazdıklarınız yine
menü tarafından yakalanır. Girdiyi engellemek için Sistem > Ayarlar altındaki "Menü Açıkken TÜM
Oyun Girdisini Engelle" seçeneğini açın.

## Kurulum

1. Zip dosyasını [Releases](https://github.com/Alexr03/x3Vice/releases) sayfasından indirip açın.
2. `x3Vice.dll` dosyasını ve `x3viceStuff` klasörünü larp'ın mods klasörüne,
   `%LOCALAPPDATA%\larp\mods` içine sürükleyin (klasör yoksa oluşturun).
3. Oyunu başlatın ve Page Down tuşuna basın (Page Up, duvardan geçme modunu açıp kapatır). Tuş,
   `x3viceStuff/x3viceConfig.ini` içindeki `open_key` değeridir ve Sistem > Ayarlar bölümünden
   değiştirilebilir.

Kurulumun tamamı bu kadar; güncellemek için de aynı şekilde sürüklemeniz yeterli. Ayarlarınız ve
kayıtlı verileriniz zip içinde olmadığından korunur. x3Vice'ı kaldırmak için bu ikisini silin.

Mod yükleyici kullanmıyorsanız `x3Vice.dll` dosyasının adını `dxgi.dll` yapın ve `x3viceStuff` ile
birlikte oyunu görüntüleyen programın yanına koyun.

Sürümler GitHub Actions ile derlenir (`.github/workflows/release.yml`): `release/<version>` adlı
bir branch gönderildiğinde o sürüm `v<version>` etiketiyle yayımlanır. `Cargo.toml` içindeki sürüm
bununla eşleşmelidir.

**Menüyü Türkçe kullanmak için:** Sistem (System) > Ayarlar (Settings) > Menu Language seçeneğinden
Sol/Sağ tuşlarıyla **Türkçe**'yi seçin.

## Derleme

Windows üzerinde Rust 1.88 veya üzeri gerekir.

```
cargo build --release      # target\release\dxgi.dll
cargo test --release
```

`scripts/package-release.ps1`, sürüm zip dosyasını `dist` içine oluşturur.

Menü üzerinde çalışırken üç test anahtarı işe yarar. Her biri
`cargo test --release --lib` için bir ortam değişkenidir:

| Değişken | Yazdığı çıktı |
| --- | --- |
| `X3VICE_SHOTS=<dir>` | BMP olarak işlenmiş birkaç sayfa |
| `X3VICE_TREE=<file>` | menünün tamamı, metin olarak |
| `X3VICE_HIDDEN=<file>` | hiçbir sayfanın göstermediği seçenekler |

Menü `src/layout.rs` dosyasındadır: her biri `src/menu.rs` içinde oluşturulan satırlardan
derlenen bir sayfa tablosu.

## Köken ve lisans

x3Vice, joeplenty'nin Menyoo DX12 projesinin bir fork'u olarak başladı ve MIT lisansıyla kaynak
kodu yayımlanan son sürüm olan v3.1.8'e kadarki kodunu içerir. O projenin sonraki sürümleri kapalı
kaynaklıdır; x3Vice onlardan hiçbir şey almaz ve bağımsız olarak geliştirilir. Açık kaynak kalmaya
devam edecektir.

- MIT, bkz. `LICENSE`. Lisansın gerektirdiği gibi özgün telif hakkı bildirimi korunmuştur.
- `config/rvas.json` ve `config/names.json`, Menyoo DX12 v3.1.8 sürümündeki tablolardır.
- `config/names.json` içindeki yüksekliği 0 olan konumlar, gtadb.org ve katkıcılarına ait
  [GTA VI Landmarks Data](https://map.gtadb.org) verisinden (CC BY 4.0),
  [Kerosene](https://github.com/ACDevkit/Kerosene) (MIT) tarafından yeniden biçimlendirilmiş
  hâliyle alınmıştır. Bu konumlar topluluk tarafından işaretlenmiştir ve yaklaşıktır; aynı adlı
  yerlere semt adları eklenmiştir.
- `config/names.json` içinde `Scenario: ...` kategorilerindeki animasyonlar,
  [Kerosene](https://github.com/ACDevkit/Kerosene) (MIT) projesinin senaryo listesidir.
- `config/nativedb.tsv`, [ScriptHook VI](https://github.com/modpapi/scripthook-vi) projesinden
  alınan, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) lisanslı GTA VI NativeDB'dir;
  her satırda bir native olacak şekilde yeniden biçimlendirilmiştir.
  `scripts/check-natives.py`, tüm native çağrılarını buna göre denetler.
- [Chakra Petch](https://github.com/m4rc1e/Chakra-Petch) ve
  [Barlow](https://github.com/jpt/barlow), SIL Open Font License. Lisanslar `assets/fonts`
  klasöründedir.
