# Maintainer: Muse N One (paket lokal, bukan AUR)
pkgname=muse-n-one
pkgver=0.5.0
pkgrel=1
pkgdesc="Muse N One - JRPG pixel open-world (Rust + macroquad)"
arch=('x86_64')
license=('custom')
depends=('glibc' 'alsa-lib' 'libx11' 'mesa')
source=("muse-n-one-$pkgver-linux-x86_64.tar.gz")
sha256sums=('SKIP')

package() {
    cd "$srcdir/muse-n-one-$pkgver-linux-x86_64"
    install -Dm755 muse-n-one "$pkgdir/usr/bin/muse-n-one"
    install -Dm644 muse-n-one.desktop \
        "$pkgdir/usr/share/applications/muse-n-one.desktop"
    install -Dm644 README-LINUX.md \
        "$pkgdir/usr/share/doc/$pkgname/README-LINUX.md"
    install -Dm644 SOUNDS.md \
        "$pkgdir/usr/share/doc/$pkgname/SOUNDS.md"
}
