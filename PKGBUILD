# Maintainer: Praxis1071 <mehmet.boztepe.tech@gmail.com>
pkgname=praxfetch
pkgver=0.1.0
pkgrel=1
pkgdesc='Linux sistem bilgilerini hızlı ve sade biçimde gösteren araç'
arch=('x86_64')
url='https://github.com/Praxis1071/praxfetch'
license=('MIT')
depends=('glibc' 'gcc-libs')
makedepends=('cargo' 'git')
source=("git+${url}.git#tag=v${pkgver}")
sha256sums=('SKIP')

prepare() {
  cd "${srcdir}/${pkgname}"
  export RUSTUP_TOOLCHAIN=stable
  cargo fetch --locked --target x86_64-unknown-linux-gnu
}

build() {
  cd "${srcdir}/${pkgname}"
  export RUSTUP_TOOLCHAIN=stable
  export CARGO_TARGET_DIR=target
  cargo build --frozen --release
}

check() {
  cd "${srcdir}/${pkgname}"
  export RUSTUP_TOOLCHAIN=stable
  export CARGO_TARGET_DIR=target
  cargo test --frozen
}

package() {
  cd "${srcdir}/${pkgname}"
  install -Dm755 target/release/praxfetch "${pkgdir}/usr/bin/praxfetch"
  install -Dm644 LICENSE "${pkgdir}/usr/share/licenses/${pkgname}/LICENSE"
  install -Dm644 README.md "${pkgdir}/usr/share/doc/${pkgname}/README.md"
}
