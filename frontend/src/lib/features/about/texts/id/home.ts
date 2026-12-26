import type { home as english } from '../en/home.ts';

export const home: typeof english = {
  title: 'Sunibgram: media sosial untuk mahasiswa di Indonesia',
  description:
    'Postingan, komunitas, acara, dan pesan untuk mahasiswa di Indonesia. Gratis, tanpa iklan, langsung di browser. Sekarang tersedia untuk mahasiswa BINUS University.',
  heading: 'Media sosial untuk mahasiswa.',
  lead: 'Postingan, komunitas, acara, dan pesan. Setiap akun dibuka dengan email kampus.',
  join: 'Gabung dengan email BINUS',
  available: 'Sekarang tersedia di',
  demo: 'Aplikasinya berjalan sendiri: postingan, komunitas, acara, pesan, grup, postingan tersimpan, feed, Insights, dan kolom',
  account: {
    title: 'Satu akun untuk seisi kampus.',
    text: 'Kamu masuk dengan email kampus, dan fakultasmu muncul di samping namamu. Akun yang sama membuka feed, UKM, acara, dan pesanmu.',
  },
  parts: {
    title: 'Yang bisa kamu lakukan di sini.',
    cards: [
      {
        to: '/about/posts',
        name: 'Postingan',
        text: 'Tulis sampai 500 karakter, dengan foto, GIF, atau polling. Bisa tetap ada, bisa juga hilang setelah 24 jam.',
        link: 'Lihat postingan',
      },
      {
        to: '/about/communities',
        name: 'Komunitas',
        text: 'Buka UKM-mu untuk semua orang, atau biarkan admin memilih siapa yang masuk.',
        link: 'Lihat komunitas',
      },
      {
        to: '/about/messages',
        name: 'Pesan',
        text: 'Kirim ke satu orang atau satu grup, dengan foto, GIF, dan pesan suara.',
        link: 'Lihat pesan',
      },
      {
        to: '/about/events',
        name: 'Acara',
        text: 'Semua mahasiswa bisa menambahkan acara. Yang resmi diperiksa admin dulu.',
        link: 'Lihat acara',
      },
      {
        to: '/about/feeds',
        name: 'Feed',
        text: 'Baca fakultasmu, orang yang kamu ikuti, atau feed yang kamu susun sendiri.',
        link: 'Lihat feed',
      },
    ],
  },
  facts: {
    title: 'Sunibgram secara singkat.',
    rows: [
      { name: 'Apa ini', text: 'Media sosial untuk mahasiswa di Indonesia.' },
      { name: 'Siapa yang bisa gabung', text: 'Untuk sekarang, mahasiswa BINUS University dengan email @binus.ac.id.' },
      { name: 'Harga', text: 'Gratis. Tidak ada iklan dan tidak ada paket berbayar.' },
      { name: 'Dibuka di mana', text: 'Di browser HP atau laptopmu. Tidak perlu memasang apa pun.' },
      { name: 'Siapa pembuatnya', text: 'Mahasiswa di Jakarta. Ini bukan produk resmi BINUS.' },
    ],
  },
  questions: {
    title: 'Sebelum kamu gabung.',
    rows: [
      {
        name: 'Aku kuliah di kampus lain. Bisa gabung?',
        text: 'Belum. Untuk sekarang akun butuh email @binus.ac.id. Kami mengirim kode ke alamat itu untuk memastikan email itu milikmu.',
      },
      {
        name: 'Siapa yang bisa melihat postinganku?',
        text: 'Semua yang punya akun. Kalau akunmu privat, hanya pengikut yang kamu terima. Postingan di komunitas tertutup hanya untuk anggotanya.',
      },
      {
        name: 'Aplikasinya pakai bahasa Indonesia?',
        text: 'Halaman-halaman ini tersedia dalam bahasa Inggris dan Indonesia. Tombol di aplikasinya masih bahasa Inggris. Kamu bebas menulis dalam bahasa apa saja.',
      },
      {
        name: 'Bisa posting tanpa nama?',
        text: 'Tidak. Setiap postingan menampilkan username akunnya, dan setiap akun dibuka dengan email kampus.',
      },
      {
        name: 'Apakah kalian bisa membaca pesanku?',
        text: 'Teksnya dienkripsi di database kami, tetapi kuncinya ada di kami. Ini bukan enkripsi end-to-end, jadi jangan kirim kata sandi.',
      },
      {
        name: 'Bagaimana cara keluar?',
        text: 'Di Settings, bagian Account. Sejak saat itu tidak ada yang bisa melihat akunmu, dan setelah 30 hari kami menghapusnya untuk selamanya. Masuk lagi sebelum itu kalau kamu berubah pikiran.',
      },
    ],
  },
};
