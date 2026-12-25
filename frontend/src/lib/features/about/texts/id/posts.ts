import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const posts: FeatureText = {
  title: 'Postingan di Sunibgram: balasan, quote, polling, dan postingan 24 jam',
  description:
    'Tulis sampai 500 karakter dengan foto, GIF, atau polling. Balas, repost, dan quote, posting untuk 24 jam saja, dan lihat seberapa sering postinganmu dilihat.',
  heading: 'Bilang ke seisi kampus.',
  lead: 'Tulis, balas, repost, dan bertanya. Setiap postingan menampilkan username dan fakultas penulisnya.',
  onPage: 'Di halaman ini',
  sections: [
    {
      id: 'replies',
      tab: 'Balasan',
      scene: 'reply',
      name: 'Balasan tetap di bawah postingannya',
      text: 'Jawaban berada di bawah postingan yang dibalas. Ketik @ dan huruf pertama sebuah nama untuk mengajak orangnya.',
      points: [
        'Urutkan balasan dengan Top atau Recent',
        'Pilih siapa yang boleh membalas: semua orang, yang kamu ikuti, atau yang saling mengikuti',
        'Sambung sampai sepuluh postingan jadi satu utas',
      ],
      demo: 'Sebuah balasan ditulis dengan mention, dikirim, lalu balasan lain disukai',
    },
    {
      id: 'reposts',
      tab: 'Repost',
      scene: 'repost',
      name: 'Repost, atau tambahkan kata-katamu',
      text: 'Repost meneruskan postingan apa adanya. Quote menaruhnya di bawah kata-katamu, dengan nama penulisnya tetap terlihat.',
      points: [
        'Repost dan Quote ada di tombol yang sama',
        'Batalkan repost dari tombol itu juga',
        'Share mengirim postingan ke chat, atau menyalin tautannya',
      ],
      demo: 'Sebuah postingan di-repost, lalu di-quote dengan satu kalimat sendiri',
    },
    {
      id: 'polls',
      tab: 'Polling',
      scene: 'poll',
      name: 'Tanya lewat polling',
      text: 'Dua sampai empat pilihan, dibuka dari satu jam sampai tujuh hari. Hasilnya terlihat setelah kamu memilih.',
      points: [
        'Pilihan bisa diberi foto',
        'Polling tutup sendiri, dan hasilnya tetap ada',
        'Polling hanya untuk postingan ke semua orang, bukan di komunitas',
      ],
      demo: 'Satu suara di polling memunculkan hasilnya, lalu polling baru dengan dua pilihan diposting',
    },
    {
      id: '24-hours',
      tab: '24 jam',
      scene: 'day',
      name: 'Postingan yang bertahan 24 jam',
      text: 'Untuk tiket lebih atau kue gratis. Tekan ikon jam di postingan baru, dan besok postingan itu sudah hilang dari feed.',
      points: [
        'Balasan masuk ke pesanmu',
        'Hanya kamu yang melihat siapa yang menyukainya',
        'Setelah itu masuk arsip yang hanya bisa kamu buka',
      ],
      demo: 'Postingan baru diatur untuk 24 jam dan muncul di feed dengan sisa waktunya',
    },
    {
      id: 'insights',
      tab: 'Insights',
      scene: 'insights',
      name: 'Lihat hasil postinganmu',
      text: 'Insights menghitung seberapa sering postinganmu dilihat, dan di mana orang menemukannya. Orang lain tidak bisa membuka punyamu.',
      points: [
        '7, 30, atau 90 hari terakhir',
        'Balasan, suka, repost, dan pengikut baru',
        'Setiap postingan juga punya angkanya sendiri',
      ],
      demo: 'Halaman Insights, diganti dari 30 hari ke 7 lalu ke 90',
    },
  ],
  limits: {
    title: 'Isi satu postingan.',
    rows: [
      { name: 'Teks', text: 'Sampai 500 karakter.' },
      { name: 'Foto dan video', text: 'Sampai empat dalam satu postingan. GIF ikut dihitung.' },
      { name: 'Polling', text: 'Dua sampai empat pilihan, sebagai ganti foto.' },
      { name: 'Ikon jam', text: 'Membuat postingan yang hilang setelah 24 jam.' },
      { name: 'Postingan berikutnya', text: 'Sampai sepuluh berurutan jadi satu utas.' },
      { name: 'Siapa yang boleh membalas', text: 'Semua orang, yang kamu ikuti, atau yang saling mengikuti.' },
      { name: 'Draf', text: 'Sampai 50, tersimpan di browsermu tanpa fotonya.' },
      { name: 'Setelah diposting', text: 'Kamu bisa mengedit, menyematkan, mengarsipkan, atau menghapusnya.' },
    ],
  },
};
