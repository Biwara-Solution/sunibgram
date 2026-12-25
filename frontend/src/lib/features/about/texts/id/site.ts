import type { site as english } from '../en/site.ts';

export const site: typeof english = {
  menu: 'Menu',
  close: 'Tutup',
  back: 'Kembali',
  menuLabel: 'Tentang Sunibgram',
  features: {
    name: 'Fitur',
    columns: [
      [
        {
          to: '/about/posts',
          name: 'Postingan',
          links: [
            { to: '/about/posts#replies', name: 'Balasan', text: 'Jawaban tetap di bawah postingan.' },
            { to: '/about/posts#reposts', name: 'Repost', text: 'Tambah katamu kalau mau.' },
            { to: '/about/posts#polls', name: 'Polling', text: 'Dua sampai empat pilihan.' },
            { to: '/about/posts#24-hours', name: 'Post 24 jam', text: 'Besoknya hilang dari feed.' },
          ],
        },
      ],
      [
        {
          to: '/about/communities',
          name: 'Komunitas',
          links: [
            { to: '/about/communities#joining', name: 'Cara gabung', text: 'Langsung masuk, atau izin dulu.' },
            { to: '/about/communities#finding', name: 'Cari komunitas', text: 'Lihat per kategori.' },
            { to: '/about/communities#posts', name: 'Khusus anggota', text: 'Yang ditulis tetap di dalam.' },
            { to: '/about/communities#admins', name: 'Alat admin', text: 'Permintaan, aturan, dan peran.' },
          ],
        },
      ],
      [
        {
          to: '/about/messages',
          name: 'Pesan',
          links: [
            { to: '/about/messages#groups', name: 'Chat grup', text: 'Sampai 100 orang.' },
            { to: '/about/messages#media', name: 'Pesan suara', text: 'Juga foto, GIF, dan video.' },
          ],
        },
        {
          to: '/about/events',
          name: 'Acara',
          links: [
            { to: '/about/events#official', name: 'Acara resmi', text: 'Berkasnya diperiksa admin.' },
            { to: '/about/events#your-own', name: 'Acaramu sendiri', text: 'Semua mahasiswa bisa buat.' },
          ],
        },
      ],
      [
        {
          to: '/about/feeds',
          name: 'Feed',
          links: [
            { to: '/about/feeds#faculty', name: 'Fakultasku', text: 'Hanya dari fakultasmu.' },
            { to: '/about/feeds#own', name: 'Feed buatanmu', text: 'Dari topik dan orang.' },
            { to: '/about/feeds#columns', name: 'Kolom', text: 'Sampai lima feed berdampingan.' },
            { to: '/about/feeds#saved', name: 'Tersimpan', text: 'Dirapikan ke dalam koleksi.' },
          ],
        },
      ],
    ],
    pages: [
      { to: '/about/posts', name: 'Postingan' },
      { to: '/about/communities', name: 'Komunitas' },
      { to: '/about/messages', name: 'Pesan' },
      { to: '/about/events', name: 'Acara' },
      { to: '/about/feeds', name: 'Feed' },
    ],
    card: { to: '/about/news/24-hour-posts-columns-and-insights', title: 'Postingan 24 jam, kolom, dan Insights.', link: 'Lihat di aplikasinya' },
  },
  groups: [
    {
      name: 'Bantuan',
      card: { to: '/about/algorithm', title: 'Tanya kenapa sebuah postingan muncul, dan kamu dapat jawabannya.', link: 'Cara kerja feed' },
      links: [
        { to: '/about/help', name: 'Pusat bantuan', text: 'Jawaban untuk pertanyaan yang sering muncul.' },
        { to: '/about/algorithm', name: 'Cara kerja feed', text: 'Yang menentukan urutan di For you.' },
        { to: '/about/privacy', name: 'Privasi', text: 'Apa yang kami simpan, dan berapa lama.' },
        { to: '/about/terms', name: 'Ketentuan', text: 'Aturan memakai Sunibgram.' },
      ],
    },
    {
      name: 'Cerita kami',
      card: { to: '/about/news', title: 'Versi 2.0 punya Insights untuk postinganmu.', link: 'Buka pembaruan' },
      links: [
        { to: '/about/mission', name: 'Misi', text: 'Yang kami inginkan untuk kampus.' },
        { to: '/about/story', name: 'Cerita', text: 'Kenapa mahasiswa memulai ini.' },
        { to: '/about/use-cases', name: 'Contoh pemakaian', text: 'Satu kelas, satu UKM, minggu pertama.' },
        { to: '/about/company', name: 'Siapa kami', text: 'Siapa kami, dan siapa yang bukan.' },
      ],
    },
  ],
  news: 'Pembaruan',
  theme: 'Terang atau gelap',
  join: 'Buat akun',
  login: 'Masuk',
  openFeed: 'Buka feed saya',
  about: 'Tentang kami',
  position:
    'Sunibgram adalah media sosial untuk mahasiswa di Indonesia. Sekarang sudah tersedia untuk mahasiswa BINUS.',
  madeBy: 'Dibuat oleh mahasiswa di Jakarta. Bukan produk resmi BINUS.',
  demo: {
    loading: 'Memuat demo',
    failed: 'Demo gagal dimuat. Muat ulang halaman ini untuk mencoba lagi.',
  },
  end: {
    title: 'Email kampusmu sudah cukup untuk masuk.',
    text: 'Isi tiga formulir pendek, dan akunmu sudah jadi.',
    write: 'Tulis ke tim kami',
  },
};
