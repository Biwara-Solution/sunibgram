import type { news as english } from '../en/news.ts';
import { versions } from './versions.ts';

export const news: typeof english = {
  title: 'Pembaruan Sunibgram: yang baru di setiap versi',
  description: 'Setiap versi Sunibgram lengkap dengan tanggalnya: yang baru, yang lebih baik, yang diperbaiki, dan yang dihapus.',
  heading: 'Pembaruan',
  lead: 'Apa yang berubah di Sunibgram, dan kapan.',
  all: 'Semua versi',
  test: 'Uji coba tertutup',
  read: 'Lihat di aplikasinya',
  back: 'Kembali ke pembaruan',
  kinds: { added: 'Baru', better: 'Lebih baik', fixed: 'Diperbaiki', removed: 'Dihapus' },
  versions,
  articles: [
    {
      slug: '24-hour-posts-columns-and-insights',
      date: '2026-12-25',
      title: 'Postingan 24 jam, kolom, dan Insights',
      description: 'Yang baru di Sunibgram sejak beta, dan di mana kamu menemukannya.',
      parts: [
        {
          name: 'Postingan yang hilang besoknya',
          text: [
            'Tekan ikon jam di postingan baru, dan 24 jam kemudian postingan itu hilang. Balasan masuk ke pesanmu, dan hanya kamu yang melihat siapa yang menyukainya. Setelah itu postingannya ada di arsipmu.',
            'Sekarang kamu juga bisa menulis sampai sepuluh postingan sekaligus, dan semuanya jadi satu utas. Arsip menurunkan postingan dari profilmu tanpa menghapusnya. Restore mengembalikannya bersama suka dan balasannya.',
          ],
          scene: 'day',
          demo: 'Postingan baru diatur untuk 24 jam dan muncul di feed dengan sisa waktunya',
        },
        {
          name: 'Feed berdampingan',
          text: [
            'Di layar lebar, buka Feed options di atas Home dan pilih Open columns. Muat sampai lima, misalnya For you, Following, dan Activity.',
            'Kamu juga bisa membuat feed sendiri dari topik dan orang. Jadikan publik, dan orang lain bisa menambahkannya.',
          ],
          scene: 'columns',
          demo: 'Fakultasku ditambahkan sebagai kolom dan digeser ke kiri',
        },
        {
          name: 'Angka-angkamu',
          text: [
            'Insights menunjukkan seberapa sering postinganmu dilihat dan di mana, untuk 7, 30, atau 90 hari terakhir. Letaknya di profilmu, dan hanya kamu yang bisa membukanya.',
          ],
          scene: 'insights',
          demo: 'Halaman Insights, diganti dari 30 hari ke 7 lalu ke 90',
        },
        {
          name: 'Dan tampilan baru',
          text: ['Seluruh aplikasi digambar ulang, terang dan gelap. Ada yang kurang? Pilih Send feedback di menu.'],
        },
      ],
    },
    {
      slug: 'sunibgram-enters-beta',
      date: '2026-06-03',
      title: 'Sunibgram dibuka untuk semua mahasiswa BINUS',
      description: 'Beta dimulai hari ini. Ini yang sudah bisa dipakai, dan cara bergabung.',
      parts: [
        {
          name: 'Pintunya dibuka',
          text: [
            'Hari ini Sunibgram kami buka untuk semua yang punya email @binus.ac.id. Sebelumnya hanya uji coba tertutup. Mulai hari ini siapa pun di kampus bisa masuk, mengisi profil, dan memposting.',
          ],
        },
        {
          name: 'Yang sudah bisa dipakai',
          text: [
            [
              'Bergabung dengan email BINUS dan sebuah kode.',
              'Postingan: menulis, membalas, menyukai, menyimpan, dan repost.',
              'Profil dengan foto dan bio, dan saling mengikuti.',
              'Komunitas untuk UKM, kelompok belajar, atau minatmu, dengan aturan, peran, dan permintaan bergabung.',
              'Feed khusus fakultasmu.',
              'Pesan berdua dan grup, dengan foto, GIF, dan pesan suara.',
              'Acara, dengan pemeriksaan admin untuk yang resmi.',
              'Pencarian, mention, akun privat, dan Activity yang langsung masuk.',
            ],
          ],
        },
        {
          name: 'Cara bergabung',
          text: [
            '[Buat akun](/signup) dengan email BINUS dan kode yang kami kirim. Tidak ada daftar tunggu, dan kamu tidak perlu undangan.',
            'Ada yang rusak, atau kamu punya ide? Pilih Send feedback di menu.',
          ],
        },
      ],
    },
  ],
};
