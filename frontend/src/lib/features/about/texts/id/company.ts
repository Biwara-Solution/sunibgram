import type { CompanyText } from '#lib/features/about/texts/page.ts';

export const company: CompanyText = {
  title: 'Siapa pembuat Sunibgram: mahasiswa di Jakarta, bukan Universitas BINUS',
  description:
    'Sunibgram dibuat oleh tim mahasiswa di Jakarta, dan bukan produk resmi Universitas BINUS. Siapa kami, siapa yang bukan, dan cara menghubungi kami.',
  heading: 'Dibuat oleh mahasiswa.',
  lead: 'Sunibgram adalah proyek mahasiswa dari Jakarta. Kami yang membuat, menjalankan, dan membalas emailnya.',
  letter: {
    title: 'Halo,',
    text: [
      'Kami tim mahasiswa yang membuat media sosial untuk mahasiswa di Indonesia.',
      'Kami bukan Universitas BINUS. Sunibgram bukan produk resminya, dan universitas tidak mensponsori atau bekerja sama dengan kami. Kami juga tidak berbicara atas namanya.',
      'Sunibgram gratis. Tidak ada iklan dan tidak ada paket berbayar. Untuk sekarang, Sunibgram dibuka untuk mahasiswa BINUS di kedelapan kampusnya.',
    ],
    from: 'Tim Sunibgram, Jakarta',
  },
  contact: {
    title: 'Tulis ke kami.',
    rows: [
      { name: 'Pertanyaan dan ide', text: 'Pilih Send feedback di menu aplikasi, atau kirim email.', to: 'mailto:sunibgram@gmail.com', link: 'sunibgram@gmail.com' },
      { name: 'Masalah keamanan', text: 'Pakai subjek Security report, dan beri kami waktu untuk memperbaikinya sebelum kamu ceritakan ke orang lain.', to: 'mailto:sunibgram@gmail.com?subject=Security%20report', link: 'Kirim laporan keamanan' },
      { name: 'Soal datamu', text: 'Untuk melihat, membetulkan, atau menghapus datamu, tulis dari email BINUS-mu. Kami menjawab dalam 3 hari.', to: '/about/privacy#your-controls', link: 'Hakmu' },
      { name: 'Soal postingan atau orang', text: 'Laporkan di aplikasi. Admin membacanya, dan orangnya tidak diberi tahu siapa pelapornya.', to: '/about/help#safety', link: 'Cara melapor' },
    ],
  },
};
