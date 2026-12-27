# Maintainer: James McMahon
pkgname=greetd-tuigreet-carbon14
pkgver=0.11.2
pkgrel=1
pkgdesc='Tuigreet with a personal Carbon-14 Conway Life theme'
arch=('x86_64')
url='https://github.com/ScottishTapWater/carbon-14-tuigreet'
license=('GPL-3.0-only')
depends=('glibc' 'greetd' 'libgcc' 'systemd')
makedepends=('cargo' 'patch')
provides=('greetd-tuigreet' 'greetd-greeter' 'tuigreet')
conflicts=('greetd-tuigreet' 'tuigreet')
source=("tuigreet-$pkgver.tar.gz::https://github.com/tuigreet/tuigreet/archive/refs/tags/$pkgver.tar.gz"
        'carbon14.patch')
sha256sums=('e8b422ae7b32c3e82b2610664fea549b3148a7e661f4ae3b89b9a36eea1be8a9'
            '234003d1c940b95786895051dbaa8e41a4de4640637c16d243438f27da91ea3a')

prepare() {
  cd "$srcdir/tuigreet-$pkgver"
  patch -Np1 -i "$srcdir/carbon14.patch"
}

build() {
  cd "$srcdir/tuigreet-$pkgver"
  RUSTUP_TOOLCHAIN=stable cargo fetch --locked
  RUSTUP_TOOLCHAIN=stable cargo build --release --locked --offline -p tuigreet
}

check() {
  cd "$srcdir/tuigreet-$pkgver"
  RUSTUP_TOOLCHAIN=stable cargo test --locked --offline -p tuigreet -- --test-threads=1
}

package() {
  cd "$srcdir/tuigreet-$pkgver"
  install -Dm755 target/release/tuigreet "$pkgdir/usr/bin/tuigreet"
  install -Dm644 carbon-14.toml "$pkgdir/usr/share/tuigreet/carbon-14.toml"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
