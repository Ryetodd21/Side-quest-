# Maintainer: Muse N One (paket lokal, bukan AUR)
pkgname=muse-n-one
# pkgver harus sama dengan version Cargo.toml (cek saat rilis)
pkgver=0.5.1
pkgrel=1
pkgdesc="Muse N One - JRPG pixel open-world (Rust + wgpu/winit)"
arch=('x86_64')
license=('custom')
depends=('glibc' 'alsa-lib' 'libx11' 'libxkbcommon' 'wayland' 'mesa' 'vulkan-icd-loader')
source=("muse-n-one-$pkgver-linux-x86_64.tar.gz")
# SKIP disengaja: tarball lokal dibangun sendiri di mesin ini,
# checksum akan basi tiap rebuild; untuk distribusi isi sha256 nyata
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
