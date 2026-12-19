# praxfetch

Rust ile yazılmış, hızlı ve alt süreç başlatmayan bir Linux sistem bilgisi görüntüleme aracı.

## praxfetch ne yapar?

praxfetch, harici komutlar çalıştırmak yerine Linux çekirdeği ve sistem üstverilerini doğrudan okur. Üç temel ilke üzerine tasarlanmıştır:

- **Hızlı başlangıç:** Tespit işlemlerini küçük tutar ve harici komut çalıştırmaz.
- **Dürüst çıktı:** Kullanılamayan verileri tahmin etmek yerine kullanılamıyor olarak bildirir.
- **Önce Arch doğruluğu:** Daha geniş uyumluluk iddialarında bulunmadan önce Arch Linux x86_64 ve CachyOS üzerinde davranışı doğrular; /proc, /sys, /etc/os-release ve POSIX API'leri gibi belgelenmiş Linux arayüzlerini kullanır.

## Mevcut modüller

- **Kullanıcı / Ana makine adı** — $USER + /proc/sys/kernel/hostname
- **İşletim sistemi** — /etc/os-release; bulunamazsa /usr/lib/os-release kullanılır. Görüntüleme için öncelik PRETTY_NAME alanındadır.
- **Ana makine** — Kullanılabilir olduğunda DMI üreticisi/ürün bilgisi
- **Çekirdek** — /proc/sys/kernel/osrelease
- **Çalışma süresi** — /proc/uptime; bozuk veya kullanılamayan değerler uydurma sıfır yerine bilinmiyor olarak bildirilir.
- **Yük ortalaması** — /proc/loadavg; bozuk veya eksik alanlar, sonraki değerlerin yanlış sütunlara kaydırılması yerine kullanılamıyor olarak bildirilir.
- **Paketler** — Pacman, dpkg, APK ve RPM tespiti; modern /usr/lib/sysimage/rpm veritabanı konumu dâhil
- **Kabuk** — Kullanılabilir olduğunda $SHELL ve dışa aktarılmış kabuk sürümü değişkenleri
- **Masaüstü ortamı / Pencere yöneticisi** — XDG_CURRENT_DESKTOP / DESKTOP_SESSION
- **Terminal** — TERM_PROGRAM / TERM
- **CPU** — Model /proc/cpuinfo üzerinden alınır; çevrimiçi mantıksal iş parçacıkları ve fiziksel çekirdekler çekirdek topolojisinden belirlenir. Frekans için öncelik donanımın bildirdiği CPUFreq ölçümlerindedir; politika değerleri çevrimiçi CPU sayısına göre ağırlıklandırılır ve yalnızca gerektiğinde scaling_cur_freq değerine açıkça belirtilen bir geri dönüş yapılır.
- **CPU sıcaklığı** — Öncelik CPU paketi/kalıp okumalarındadır; hatalı olarak işaretlenmiş hwmon kanalları yok sayılır, yalnızca kontrol amaçlı AMD Tctl okumaları fiziksel sıcaklık hesabına katılmaz ve eşleşen CPU termal bölgelerine geri dönüş yapılır.
- **Bellek** — /proc/meminfo
- **Takas alanı (Swap)** — /proc/meminfo
- **Bağlı depolama** — /proc/self/mountinfo ham bayt olarak ayrıştırılır; çekirdek tarafından tanımlanan kaçışlı bağlama yolları çözülür ve UTF-8 olmayan Unix yol baytları korunur. Sahte, uzak, FUSE ve overlay dosya sistemleri dışarıda bırakılır; bind mount'lar major:minor değerine göre tekilleştirilir. Erişilebilir dosya sistemi kapasitesi, alt süreç başlatmadan POSIX statvfs() ile birleştirilir.
- **Pil** — Kullanılabilir olduğunda /sys/class/power_supply/BAT*; şarj oluyor, deşarj oluyor, dolu ve şarj olmuyor durumları korunur. Birbiriyle uyumsuz enerji/şarj birimleri karıştırılmaz ve birden fazla pil birleştirilirken geçersiz kapasite ağırlıkları reddedilir.
- **GPU** — Linux DRM/sysfs kart aygıtları ve çekirdek sürücüsü; kullanılabilir olduğunda PCI üretici/aygıt kimlikleri yerel pci.ids veritabanından çözülür, bu mümkün değilse okunabilir üretici/kimlik bilgisi gösterilir.
- **Ekran** — Bağlı DRM konektör adları; sysfs tarafından sunulan desteklenen modlar listesinden etkin çözünürlük çıkarımı yapılmaz.
- **Ağ** — Arayüz sayısı, çalışma bağlantısı durumu ve kablosuz arayüz sayısı; IP adresleri yerel arayüz API'sinden alınır.

## ASCII logosu ve varsayılan çıktı

Varsayılan ASCII logosu, Praxis profilindeki üçgen Selçuklu esintili sembolü, dikey kılıcı ve çift başlı kartalı yalnızca ASCII karakterleriyle kompakt ve simetrik biçimde yorumlar. Profildeki yazı, numara, arka plan ve neon/devre süsleri çıktıya dahil edilmez. Logo, sistem bilgileri sağında kalacak şekilde hizalanır ve dağıtıma göre renk vurgusu alır.

Varsayılan bilgi alanları: kullanıcı@ana makine, OS, KERNEL, PACKAGES, SHELL, DESKTOP, TERMINAL, CPU, GPU, MEMORY, DISK ve IP. Paket yöneticisi biliniyorsa paket sayısıyla birlikte gösterilir; CPU modeli ve anlık frekans tekrar etmeyecek şekilde kısaltılır. IP alanında etkin IPv4 tercih edilir, IPv4 yoksa IPv6 gösterilir. Bulunamayan bilgiler `unknown` olarak gösterilir; IP tespiti yalnızca yerel arayüz adreslerini okur, harici ağa bağlanmaz.

## Tasarım kısıtları

- **Sıfır alt süreç:** Command::new, kabuk çalıştırma, uname, pacman, dpkg, rpm veya benzeri harici komut çağrıları kullanılmaz.
- **Ağ erişimi yok:** Normal çalışma tamamen yereldir.
- **Yükseltilmiş yetki gerekmez:** Eksik veya okunamayan sistem dosyaları, kullanılamıyor değerine geri döner.
- **Tahmin edilen kabuk sürümü yok:** praxfetch sürümünü öğrenmek için kabuk başlatmaz.
- **Yerel donanım tespiti:** GPU, ekran, pil ve ağ verileri harici araçlar yerine Linux sysfs/proc arayüzlerinden alınır.
- **Yanıltıcı paket sayısı yok:** Arch paket sayıları varsayılan `/var/lib/pacman/local` veritabanı yolunu kullanır; pacman.conf içindeki özel `DBPath` geçersiz kılmaları henüz çözümlenmez. RPM tespit edilir ancak yerel ayrıştırıcı uygulanana kadar paket sayısı bilerek kullanılamıyor olarak bildirilir.
- **ANSI hizalama hatası yok:** Genişlikler, renk kaçış dizileri uygulanmadan önce hesaplanır.

## Komut satırı

~~~bash
praxfetch
praxfetch --no-color
NO_COLOR=1 praxfetch
praxfetch --help
praxfetch --version
~~~

`--no-color` ve standart `NO_COLOR` ortam değişkeni kuralı ANSI renklerini devre dışı bırakır.

## Kurulum

Mevcut kaynak revizyonunu kullanıcıya ait yerel Cargo ikili dosya dizinine kurun:

```bash
bash scripts/install.sh
```

Kurulum betiği optimize edilmiş sürüm ikili dosyasını derler, `$CARGO_HOME/bin` dizinine (CARGO_HOME ayarlanmamışsa `~/.cargo/bin`) kopyalar ve bu dizin PATH içinde yoksa Bash, Zsh veya Fish başlangıç yapılandırmasına ekler. Kabuk yapılandırması güncellenirse bir kez yeni terminal açın; sonrasında `praxfetch` komutunu herhangi bir dizinden doğrudan çalıştırabilirsiniz.

Mevcut kurulumu güncellemek için aynı kurulum betiğini yeniden çalıştırın. Önceki kullanıcı yerel ikili dosyasını root yetkisi gerektirmeden değiştirir.

## Derleme ve test

~~~bash
cargo fmt --all -- --check
cargo check --all-targets
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
./target/release/praxfetch
~~~

GitHub Actions iş akışı, main dalına yapılan push işlemlerinde ve pull request'lerde biçimlendirme, derleme, testler ve Clippy denetimlerini çalıştırır.

## Performans

Proje milisaniye düzeyinde başlangıç süresini hedefler. **5 ms bir hedeftir, garanti edilen bir üst sınır değildir.** Gerçek süre; dosya sistemi önbelleğinin durumuna, terminal görüntülemesine, paket veritabanının boyutuna, CPU'ya ve çalışma ortamına bağlıdır.

Paket sayımı, bazı paket veritabanlarının dizin dolaşımı veya metin ayrıştırması gerektirmesi nedeniyle potansiyel olarak maliyetli işlemlerden biridir. Alt süreç başlatmama garantisini korumak için paket yöneticisi komutu çalıştırmak yerine bu yöntem bilinçli olarak tercih edilir.

Arch Linux üzerinde tekrarlanabilir bir sıcak başlangıç ölçümü için isteğe bağlı harici kıyaslama aracını kurun ve çalıştırın:

~~~bash
sudo pacman -S hyperfine
bash scripts/benchmark-startup.sh
~~~

Betik sürüm ikili dosyasını derler, 10 ısınma ve 100 ölçüm çalıştırması yapar ve Hyperfine'ın JSON raporunu `target/benchmarks/` altına kaydeder. Ayrıca kullanılabilir olduğunda çekirdeği, mimariyi, CPU modelini, Rust sürümünü ve CPU yöneticisini yazdırır. Farklı makinelerden veya güç durumlarından alınan sonuçları eşdeğermiş gibi karşılaştırmayın.

Sürüm profili optimizasyon, ThinLTO, tek bir codegen birimi, panic durumunda sonlandırma ve sembol ayıklama kullanır. Bu ayarlar küçük ve optimize edilmiş bir sürüm ikili dosyasını hedefler; gerçek başlangıç performansı yine de gerçek donanımda ölçülmelidir.

## Mimari

Kod bilinçli olarak küçük tutulmuştur; ancak tespit ve biçimlendirme arasında yararlı bir sınır izler:

- src/info.rs — Mevcut Linux tespit, ayrıştırma, doğrulama ve biçimlendirme uygulaması; daha ileri modüler ayrıştırma ROADMAP.md içinde planlanmıştır.
- src/info/os_release.rs — os-release içindeki tırnaklı ve kaçışlı değerlerin yalıtılmış, belirleyici biçimde ayrıştırılması.
- src/info/packages.rs — Paket veritabanı tespiti ve yerel paket sayımları; Arch pacman yerel veritabanına öncelik verir.
- src/ascii.rs — Praxis sembolünün ASCII yorumu, terminal genişliğine güvenli dolgu ve dağıtımı dikkate alan renk vurguları.
- src/main.rs — Komut satırı ayrıştırması ve son sunum.

Bu yaklaşım, Fastfetch gibi olgun sistem bilgisi araçlarında kullanılan bir ilkeyi izler: tespit mantığı sunum mantığına bağlı olmamalıdır.

## Geliştirme yol haritası

Önceliklendirilmiş uygulama stratejisi, tamamlanan işler, kabul ölçütleri ve araştırma referansları [ROADMAP.md](ROADMAP.md) dosyasında tutulur. Bu dosya uygulama çalışmalarıyla birlikte güncellenmelidir; projenin geliştirme sürecindeki temel başvuru kaynağıdır.

## Lisans

MIT
