import type { StoryText } from '#lib/features/about/texts/page.ts';

export const story: StoryText = {
  title: 'Cerita kami: kenapa mahasiswa membuat Sunibgram',
  description:
    'Beberapa mahasiswa BINUS di Jakarta membuat aplikasi yang mereka inginkan di hari pertama kuliah. Awal Sunibgram di April 2026, dan perjalanannya.',
  heading: 'Aplikasi yang kami cari di hari pertama.',
  lead: 'Sunibgram dibuat oleh beberapa mahasiswa BINUS di Jakarta. Ini aplikasi yang dulu mereka inginkan waktu baru masuk kuliah.',
  begin: {
    title: 'Awalnya.',
    large: 'Kebanyakan media sosial memperlakukan semua orang sama, entah kalian satu ruang kuliah atau beda benua.',
    text: 'Untuk internet yang luas itu cocok. Untuk kampus tidak. Kami membuat yang lebih kecil. Orang yang kamu lihat di Sunibgram adalah orang yang bisa kamu temui.',
  },
  soFar: {
    title: 'Sampai sekarang.',
    rows: [
      { name: 'April 2026', text: 'Baris kode pertama.' },
      { name: 'Mei 2026', text: 'Uji coba tertutup. Postingan jalan duluan, lalu pesan, komunitas, dan acara.' },
      { name: 'Juni 2026', text: 'Beta dibuka untuk semua mahasiswa BINUS.', to: '/about/news/sunibgram-enters-beta', link: 'Baca soal hari itu' },
      { name: 'Desember 2026', text: 'Tampilan baru, postingan 24 jam, kolom, dan Insights.', to: '/about/news', link: 'Buka pembaruan' },
    ],
  },
  values: {
    title: 'Yang selalu kami pegang.',
    rows: [
      { name: 'Email dulu', text: 'Lebih baik tumbuh pelan daripada membuka pintu untuk akun yang tidak jelas orangnya.' },
      { name: 'Kecil tidak apa-apa', text: 'Feed seukuran kampus isinya lebih sedikit, dan lebih banyak yang soal minggumu.' },
      { name: 'Berdiri sendiri', text: 'Kami bukan bagian dari Universitas BINUS. Jadi keputusannya tetap dekat dengan mahasiswa yang memakainya.' },
    ],
  },
};
