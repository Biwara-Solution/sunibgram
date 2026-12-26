import type { ReadingText } from '#lib/features/about/texts/page.ts';

// The same rules as in ../en/terms.ts. Change both together.
export const terms: ReadingText = {
  title: 'Aturan memakai Sunibgram',
  description:
    'Siapa yang boleh punya akun, apa yang boleh diposting, siapa pemiliknya, cara kerja laporan, dan akibatnya kalau aturan Sunibgram dilanggar.',
  heading: 'Ketentuan',
  lead: 'Aturan memakai Sunibgram, dan apa yang bisa kamu harapkan dari kami.',
  onPage: 'Di halaman ini',
  changed: 'Terakhir diubah Desember 2026',
  short: {
    title: 'Singkatnya',
    points: [
      'Satu akun untuk tiap mahasiswa BINUS, dengan email @binus.ac.id milikmu sendiri.',
      'Yang kamu posting tetap milikmu. Posting hanya yang memang boleh kamu bagikan.',
      'Jangan mengganggu orang, menyebar bocoran ujian, atau spam. Admin membaca setiap laporan.',
      'Kami mahasiswa, bukan perusahaan besar. Simpan sendiri salinan yang penting buatmu.',
    ],
  },
  parts: [
    {
      id: 'acceptance',
      name: 'Persetujuan atas ketentuan ini',
      text: [
        'Dengan membuat akun atau memakai Sunibgram, kamu setuju untuk terikat pada ketentuan ini. Kalau tidak setuju, jangan membuat akun atau memakai layanan ini.',
        'Sunibgram dijalankan oleh tim mahasiswa, terpisah dari Universitas BINUS. Di seluruh dokumen ini, "kami" dan "Sunibgram" berarti tim tersebut.',
      ],
    },
    {
      id: 'eligibility',
      name: 'Siapa yang boleh memakai Sunibgram',
      text: [
        'Sunibgram hanya terbuka untuk mahasiswa BINUS. Untuk membuat akun, kamu harus:',
        [
          'Punya alamat email @binus.ac.id yang berlaku dan menyelesaikan verifikasi lewat email.',
          'Memberi informasi yang benar untuk profilmu, termasuk fakultasmu.',
          'Tidak punya lebih dari satu akun Sunibgram pada saat yang sama.',
          'Meminta persetujuan orang tua atau wali lebih dulu kalau kamu belum 18 tahun.',
        ],
        'Kami boleh menutup akun kalau punya alasan yang kuat untuk percaya bahwa hal-hal itu tidak terpenuhi.',
      ],
    },
    {
      id: 'your-account',
      name: 'Akunmu',
      text: [
        'Kamu bertanggung jawab atas apa yang terjadi lewat akunmu. Rahasiakan kata sandimu, dan jangan bagikan data login. Kalau kamu curiga orang lain masuk ke akunmu, ganti kata sandinya dan beri tahu kami.',
        'Kamu bisa mengedit profil, mengganti kata sandi, dan menghapus akun kapan saja di Settings. Akun yang dihapus langsung tersembunyi dan hilang selamanya setelah 30 hari. Kalau kamu masuk dalam masa itu, akunnya tetap ada. Halaman [Privasi](/about/privacy#retention) menjelaskan apa saja yang dihapus.',
      ],
    },
    {
      id: 'your-content',
      name: 'Kontenmu',
      text: [
        'Postingan, balasan, pesan, file, gambar, polling, dan konten lain yang kamu posting di Sunibgram (Konten) tetap milikmu.',
        'Dengan memposting Konten, kamu memberi Sunibgram lisensi yang tidak eksklusif dan bebas royalti untuk menyimpan, menampilkan, dan menyebarkannya di layanan ini, hanya sejauh yang diperlukan untuk menampilkannya ke orang yang kamu tuju (pengikutmu, komunitas tempat kamu memposting, orang yang kamu kirimi, dan seterusnya). Lisensi ini berakhir saat kamu menghapus Konten atau akunmu.',
        'Kamu memastikan bahwa kamu berhak memposting Kontenmu. Misalnya, media yang kamu unggah adalah milikmu, atau kamu punya izin untuk membagikannya.',
      ],
    },
    {
      id: 'acceptable-use',
      name: 'Yang tidak boleh dilakukan',
      text: [
        'Supaya Sunibgram tetap berguna dan aman untuk kampus, kamu setuju untuk tidak:',
        [
          'Melecehkan, mengancam, menyebarkan data pribadi, atau menyamar sebagai mahasiswa lain.',
          'Memposting konten yang melanggar hukum, seksual secara eksplisit, berisi kekerasan, atau dibuat untuk memancing kebencian.',
          'Membagikan bahan kecurangan akademik (bocoran ujian, jasa joki tugas, dan sejenisnya).',
          'Mengirim spam, mengambil data secara massal, atau menjalankan layanan ini secara otomatis tanpa izin tertulis dari kami.',
          'Mengakali tindakan moderasi, blokir, larangan, atau batas pemakaian.',
          'Mencoba membobol, menyelidiki, atau menguji beban layanan di luar proses laporan keamanan kami.',
          'Memakai Sunibgram untuk promosi komersial yang bukan jelas-jelas acara atau komunitas kampus.',
        ],
        'Kami boleh menghapus Konten yang melanggar aturan ini, dan menutup akun di baliknya.',
      ],
    },
    {
      id: 'communities',
      name: 'Komunitas dan moderasi',
      text: [
        'Komunitas dijalankan oleh adminnya. Mereka yang menulis dan menjaga aturannya, dan bisa mengeluarkan atau melarang anggota.',
        'Kami boleh turun tangan kalau sebuah komunitas dipakai untuk melanggar ketentuan ini, tetapi moderasi sehari-hari adalah tanggung jawab komunitas itu.',
      ],
    },
    {
      id: 'reports',
      name: 'Laporan dan tindakan',
      text: [
        'Siapa pun yang punya akun bisa melaporkan postingan atau profil yang menurutnya melanggar aturan. Admin membaca setiap laporan. Orangnya tidak diberi tahu siapa pelapornya.',
        'Saat kami menghapus postingan, penulisnya menerima alasannya di Activity. Untuk kasus yang berat atau berulang, akunnya kami tutup. Kalau menurutmu kami salah, tulis ke [sunibgram@gmail.com](mailto:sunibgram@gmail.com).',
      ],
    },
    {
      id: 'intellectual-property',
      name: 'Kekayaan intelektual Sunibgram',
      text: [
        'Nama dan logo Sunibgram, serta perangkat lunak yang menjalankan layanan ini, adalah milik tim Sunibgram. Tanpa izin tertulis dari kami, kamu tidak boleh menyalin kode sumbernya, mengambil identitas mereknya, atau mengaku sebagai Sunibgram.',
      ],
    },
    {
      id: 'termination',
      name: 'Pengakhiran',
      text: [
        'Kamu bisa menghapus akunmu di Settings kapan saja. Kami bisa menutup akunmu kalau kamu melanggar ketentuan ini, kalau kamu tidak lagi memenuhi syarat (misalnya, kamu bukan mahasiswa BINUS lagi), atau kalau hukum mewajibkannya.',
      ],
    },
    {
      id: 'disclaimer',
      name: 'Tanpa jaminan',
      text: [
        'Sunibgram disediakan sebagaimana adanya dan sebagaimana tersedia. Kami berusaha sebaik mungkin supaya tetap berjalan, tetapi kami tidak menjanjikan layanan ini bebas dari bug, gangguan, atau kehilangan data. Selalu simpan salinan sendiri dari hal yang penting.',
        'Sunibgram adalah proyek mahasiswa. Kami serius soal keamanan dan keandalan, tetapi kami bukan perusahaan besar dan tidak memberi jaminan tingkat layanan.',
      ],
    },
    {
      id: 'liability',
      name: 'Batas tanggung jawab',
      text: [
        'Sejauh diizinkan hukum yang berlaku, Sunibgram dan timnya tidak bertanggung jawab atas kerugian tidak langsung, insidental, atau konsekuensial yang timbul dari pemakaian layanan ini. Tidak ada bagian dari ketentuan ini yang menghilangkan hak yang diberikan hukum kepadamu.',
      ],
    },
    {
      id: 'changes',
      name: 'Perubahan ketentuan ini',
      text: [
        'Kami boleh memperbarui ketentuan ini saat layanannya berubah. Tanggal di atas selalu menunjukkan perubahan terakhir. Kalau perubahannya penting untukmu, kami mengirim email sebelum perubahan itu berlaku. Kalau tidak setuju, kamu bisa menghapus akunmu sebelum itu. Memakai Sunibgram setelahnya berarti kamu menerima ketentuan yang baru.',
      ],
    },
    {
      id: 'governing-law',
      name: 'Hukum yang berlaku',
      text: [
        'Ketentuan ini tunduk pada hukum Republik Indonesia. Perselisihan yang tidak bisa kita selesaikan secara informal ditangani di pengadilan di Jakarta.',
      ],
    },
    {
      id: 'contact',
      name: 'Kontak',
      text: ['Ada pertanyaan tentang ketentuan ini? Tulis ke [sunibgram@gmail.com](mailto:sunibgram@gmail.com).'],
    },
  ],
};
