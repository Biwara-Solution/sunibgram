import type { MissionText } from '#lib/features/about/texts/page.ts';

export const mission: MissionText = {
  title: 'Misi kami: media sosial seukuran kampus, Sunibgram',
  description:
    'Sunibgram ingin mahasiswa di Indonesia tahu dengan siapa mereka bicara. Apa yang kami inginkan untuk kampus, dan dampaknya di aplikasi.',
  heading: 'Tahu kamu bicara dengan siapa.',
  lead: 'Kami ingin mahasiswa di Indonesia punya tempat online yang isinya orang-orang yang mereka temui di lorong kampus.',
  question: {
    text: 'Ada yang tahu ruang 412 kosong jam berapa?',
    answers: [
      'Di media sosial yang besar, pertanyaan ini sampai ke orang yang belum pernah melihat gedungnya.',
      'Di kampus, ada yang sedang duduk di ruangan itu.',
    ],
    circle:
      'Jadi lingkarannya kami buat kecil. Kamu masuk dengan email kampus, dan fakultasmu tampil di samping nama.',
  },
  promises: {
    title: 'Dampaknya di aplikasi.',
    shown: [
      { name: 'Satu pintu', text: 'Setiap akun dibuka dengan email kampus dan kode. Setiap postingan menampilkan siapa penulisnya, dan dari fakultas mana.' },
      { name: 'Urutan yang terbuka', text: 'Postingan bisa menjelaskan kenapa kamu melihatnya, dan Following selalu dari yang terbaru.', to: '/about/algorithm', link: 'Cara kerja feed' },
      { name: 'UKM-mu', text: 'Komunitas dijalankan anggotanya. Mereka yang menulis aturannya dan menentukan siapa yang masuk.', to: '/about/communities', link: 'Lihat komunitas' },
    ],
    others: [
      { name: 'Tanpa iklan', text: 'Tidak ada yang membayar supaya tampil lebih atas, dan tidak ada perusahaan lain yang mengikutimu di sini.', to: '/about/privacy', link: 'Apa yang kami simpan' },
      { name: 'Jalan keluar', text: 'Akun bisa kamu hapus sendiri di Settings, tanpa menulis ke siapa pun.' },
    ],
  },
  now: {
    name: 'Sampai mana sekarang.',
    text: 'Mahasiswa BINUS sudah bisa bergabung hari ini. Kami ingin kampus lain di Indonesia menyusul, dan akan kami kabarkan di sini kalau sudah bisa. Tanggalnya belum ada.',
  },
};
