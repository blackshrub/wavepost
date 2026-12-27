# Mulai dengan WavePost

WavePost adalah gateway WhatsApp yang berjalan di server Anda sendiri: satu program dengan satu folder data, tanpa database terpisah.
Aplikasi Anda mengirim dan menerima pesan lewat REST API dan webhook, dan status setiap pesan bisa diikuti sampai dibaca.

## Coba tanpa ponsel

Dengan `--demo`, WhatsApp di belakangnya hanya tiruan. Tidak ada pesan yang keluar dari komputer Anda.

```sh
docker run -d --name wavepost -p 127.0.0.1:3000:3000 -v wavepost:/data -e WAVEPOST_LANGUAGE=id ghcr.io/blackshrub/wavepost --demo
docker logs wavepost
```

Log menampilkan tautan untuk membuka dashboard. Tautan itu berlaku satu kali, dalam satu jam. Tekan **Tautkan nomor**, isi **Nama** dengan `toko`,
lalu tekan **Lanjut**. Ponsel tiruan memindai kodenya sendiri, jadi Anda bisa langsung [mengirim pesan](#kirim-pesan-pertama).
Nomor `6281200000001` membaca dan membalas. Nomor yang berakhiran 463 menunjukkan seperti apa pesan yang ditolak.

Selesai mencoba? Hapus semuanya, supaya port 3000 bebas lagi: `docker rm -f wavepost && docker volume rm wavepost`

## Jalankan dengan Docker

```sh
curl -fO https://raw.githubusercontent.com/blackshrub/wavepost/main/compose.yaml
docker compose up -d
docker compose logs wavepost
```

Buka tautan dari log. Setelah itu Anda masuk dengan API key, yang ditampilkan oleh `docker compose exec wavepost cat /data/api-key`.

Port 3000 hanya bisa dibuka dari server itu sendiri. Dari laptop, jalankan dulu `ssh -L 3000:127.0.0.1:3000 anda@server`, lalu buka
tautannya. Untuk alamat publik dengan HTTPS, lihat [contoh Caddy, nginx, dan Traefik](../install.md#behind-a-proxy).

Semua data ada di volume `wavepost`. Jika volume itu dihapus, nomor Anda harus dipindai ulang.

## Tautkan nomor WhatsApp

1. Di dashboard, tekan **Tautkan nomor**, pilih **Ponsel dengan WhatsApp**, isi **Nama** dengan `toko`, lalu tekan **Lanjut**.
2. Di ponsel, buka WhatsApp, masuk ke **Perangkat tertaut**, lalu ketuk **Tautkan perangkat**.
3. Pindai kode di layar. Kalau kamera tidak bisa dipakai, tekan **Ketik kode saja**.

Nama `toko` menjadi bagian dari setiap alamat API. Coba dulu dengan nomor yang boleh hilang, karena WhatsApp bisa membatasi nomor yang
banyak mengirim ke orang yang belum pernah menghubungi Anda.

## Kirim pesan pertama

```sh
B=http://localhost:3000/v1
KEY=$(docker compose exec wavepost cat /data/api-key)    # saat mencoba dengan --demo: docker exec wavepost cat /data/api-key

curl -X POST $B/devices/toko/messages/text -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"to": "6281200000001", "text": "Pesanan Anda sudah siap.", "wait_seconds": 5}'
```

Tulis nomor dengan kode negara. `state` di jawabannya menjadi `accepted` setelah WhatsApp menerima pesan, kemudian `delivered` dan `read`.
Jika gagal, isinya `failed` dan `error` menyebutkan alasannya.

## Terima pesan lewat webhook

Daftarkan alamat program Anda satu kali. Setiap pesan masuk akan dikirim ke sana:

```sh
curl -X POST $B/webhooks -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"url": "https://example.com/hook", "events": ["message"], "secret": "rahasia yang panjang"}'
```

Penerima siap pakai dalam Node.js dan Python, yang juga memeriksa tanda tangan setiap event, ada di [Langkah pertama](../first-steps.md#receive-messages).
Jawab dulu, baru kerjakan sisanya: penerima yang butuh lebih dari 15 detik akan mendapat event yang sama lagi. Di dalam Docker, `localhost`
berarti container itu sendiri, jadi pakai alamat yang bisa dijangkau dari container. Belum punya alamat publik? Baca pesan masuk langsung di terminal:

```sh
curl -N "$B/events?device=toko&events=message" -H "Authorization: Bearer $KEY"
```

## Dashboard berbahasa Indonesia

Buka menu dengan nama Anda, pilih **Bahasa**, lalu Bahasa Indonesia. Supaya berlaku untuk semua orang, tambahkan ini di bawah `wavepost:` dalam
`compose.yaml`, lalu jalankan `docker compose up -d` lagi:

```yaml
    environment:
      WAVEPOST_LANGUAGE: id
```

## Perbarui

```sh
docker compose exec wavepost wavepost backup /data    # meminta kata sandi, minimal 12 karakter
docker compose pull && docker compose up -d
```

Nomor Anda tetap tertaut. Pesan yang masuk selama pembaruan datang setelah WavePost berjalan lagi.

## Baca selanjutnya

Halaman lainnya berbahasa Inggris:

- [Langkah pertama](../first-steps.md): kirim gambar dan PDF, nomor kedua, cari pesan
- [Instalasi](../install.md): panel hosting, HTTPS, proxy, tanpa Docker
- [Event](../events.md): isi webhook, kolom demi kolom
- [Jaga nomor Anda](../keep-your-number.md): apa yang membuat nomor dibatasi, dan apa yang harus dilakukan
- [Semua fitur dan pengaturan](../../README.md)
