import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const communities: FeatureText = {
  title: 'Komunitas di Sunibgram: tempat untuk UKM, kelas, atau hobimu',
  description:
    'Buat komunitas untuk UKM, kelas, atau hobi. Buka untuk semua orang atau terima anggotanya sendiri, tulis aturanmu, dan kumpulkan obrolannya di satu tempat.',
  heading: 'Satu ruang untuk tiap UKM.',
  lead: 'Grup kelas, klub film, teman main badminton. Masing-masing punya halaman, aturan, dan adminnya sendiri.',
  onPage: 'Di halaman ini',
  sections: [
    {
      id: 'joining',
      tab: 'Bergabung',
      scene: 'communities',
      name: 'Publik atau privat',
      text: 'Semua orang bisa membaca komunitas publik dan langsung bergabung. Komunitas privat minta izin adminnya dulu, dan hanya anggota yang membaca postingannya.',
      points: [
        'Ikon gembok di samping nama menandai komunitas privat',
        'Permintaanmu menunggu sampai admin menjawab',
        'Kamu bisa keluar kapan saja',
      ],
      demo: 'Seseorang minta masuk ke komunitas privat, bergabung dengan yang publik, lalu membukanya',
    },
    {
      id: 'finding',
      tab: 'Mencari',
      scene: 'finding',
      name: 'Cari yang cocok',
      text: 'Cari lewat nama, atau lihat per kategori seperti Arts, Career, Gaming, Sports, atau Volunteering.',
      points: [
        'Baca deskripsi dan aturannya sebelum bergabung',
        'Lihat siapa saja anggotanya',
        'Belum ada yang cocok? Buat sendiri lewat tombol plus',
      ],
      demo: 'Daftarnya disaring ke Arts, lalu satu komunitas dibuka dan diikuti',
    },
    {
      id: 'posts',
      tab: 'Postingan',
      scene: 'members',
      name: 'Postingan untuk anggota',
      text: 'Yang kamu tulis di sana menampilkan nama komunitasnya. Di komunitas privat, tulisanmu tetap di antara anggota.',
      points: [
        'Urutkan dari yang terbaru atau yang teratas',
        'Semua foto dan video komunitas ada di satu tab',
        'Acara komunitas punya tab sendiri',
      ],
      demo: 'Seorang anggota menulis postingan di komunitas, dan postingannya muncul paling atas',
    },
    {
      id: 'admins',
      tab: 'Admin',
      scene: 'admins',
      name: 'Admin yang mengatur',
      text: 'Pembuat komunitas jadi admin pertama, dan bisa menjadikan anggota lain admin juga.',
      points: [
        'Terima atau tolak permintaan',
        'Sematkan satu postingan yang perlu dilihat semua orang',
        'Keluarkan postingan atau anggota, atau blokir seseorang dengan alasannya',
      ],
      demo: 'Seorang admin menerima dua permintaan dan menyematkan satu postingan',
    },
  ],
  limits: {
    title: 'Sebelum kamu membuatnya.',
    rows: [
      { name: 'Nama', text: 'Sampai 50 karakter.' },
      { name: 'Kategori', text: 'Satu, supaya gampang ditemukan.' },
      { name: 'Untuk apa', text: 'Sampai 2.000 karakter. Dua kalimat pertama yang paling banyak dibaca.' },
      { name: 'Siapa yang bisa bergabung', text: 'Semua orang, atau hanya yang diterima admin.' },
      { name: 'Aturan', text: 'Sampai sepuluh, dengan kata-katamu sendiri. Satu sudah cukup untuk mulai.' },
      { name: 'Siapa yang boleh membuat', text: 'Semua yang punya akun.' },
    ],
  },
};
