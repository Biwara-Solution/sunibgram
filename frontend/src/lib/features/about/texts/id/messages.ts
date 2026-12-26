import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const messages: FeatureText = {
  title: 'Pesan di Sunibgram: chat pribadi, grup, dan pesan suara',
  description:
    'Tulis ke satu orang atau grup sampai 100 orang. Kirim foto, video, GIF, dan pesan suara, balas satu pesan, beri reaksi, serta edit atau hapus pesanmu.',
  heading: 'Obrolkan berdua, atau bareng.',
  lead: 'Tanya soal poster di mading, atur tugas kelompok, cari siapa yang punya catatan.',
  onPage: 'Di halaman ini',
  sections: [
    {
      id: 'one-to-one',
      tab: 'Berdua',
      scene: 'messages',
      name: 'Berdua',
      text: 'Buka profil seseorang dan tulis. Kamu melihat kapan dia mengetik, dan sampai mana dia membaca.',
      points: [
        'Sampai 5.000 karakter dalam satu pesan',
        'Balas satu pesan tertentu, jadi tidak perlu menebak',
        'Blokir seseorang, dan kalian tidak bisa saling menulis lagi',
      ],
      demo: 'Sebuah pesan dikirim, lalu orang di seberang mengetik dan menjawab',
    },
    {
      id: 'groups',
      tab: 'Grup',
      scene: 'groups',
      name: 'Grup sampai 100 orang',
      text: 'Pilih orangnya, beri nama, lalu mulai. Anggota juga bisa mengajak yang lain.',
      points: [
        'Pembuat grup bisa mengeluarkan anggota',
        'Bisukan grup yang terlalu ramai',
        'Keluar tanpa perlu izin siapa pun',
      ],
      demo: 'Sebuah grup dibuat dengan dua orang, dan keduanya menjawab',
    },
    {
      id: 'media',
      tab: 'Media',
      scene: 'media',
      name: 'Foto, GIF, dan pesan suara',
      text: 'Kirim sampai empat foto atau video sekaligus, GIF, atau pesan suara kalau malas mengetik.',
      points: [
        'Pesan suara diputar langsung di chat',
        'Postingan yang kamu bagikan bisa dibuka dari pesannya',
        'File hanya terbuka lewat tautan yang bisa kedaluwarsa',
      ],
      demo: 'Gambar tiket dan pesan suara masuk, lalu pesan suaranya diputar',
    },
    {
      id: 'changes',
      tab: 'Perubahan',
      scene: 'changes',
      name: 'Kalau berubah pikiran',
      text: 'Salah jam, salah grup, salah bercanda. Edit pesannya, atau hapus untuk semua orang.',
      points: [
        'Pesan yang diedit diberi tanda',
        'Pesan yang dihapus meninggalkan catatan pendek di tempatnya',
        'Reaksi cukup satu tekan, dan satu tekan lagi untuk membatalkannya',
      ],
      demo: 'Satu pesan diberi reaksi, satu diedit, dan satu lagi dihapus untuk semua orang',
    },
  ],
  limits: {
    title: 'Siapa yang bisa membacanya.',
    rows: [
      { name: 'Kamu dan mereka', text: 'Di aplikasi, hanya orang di percakapan itu yang melihatnya.' },
      {
        name: 'Di database kami',
        text: 'Teksnya dienkripsi di sana. Kuncinya kami pegang, jadi ini bukan enkripsi end-to-end.',
      },
      { name: 'Admin', text: 'Tidak ada halaman tempat admin bisa membaca pesan.' },
      { name: 'Feed', text: 'For you tidak pernah memakai isi pesanmu.' },
      { name: 'Kata sandi', text: 'Jangan dikirim di sini, atau di chat mana pun.' },
    ],
  },
};
