import type { Version } from '#lib/features/about/texts/page.ts';

export const versions: Version[] = [
  {
    number: '2.0.0',
    date: '2026-12-25',
    title: 'Tampilan baru, dan postingan yang hilang besoknya',
    text: 'Sejak beta, seluruh aplikasi kami bangun ulang. Daftarnya panjang, jadi kami urutkan per bagian aplikasi.',
    slug: '24-hour-posts-columns-and-insights',
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Postingan',
            lines: [
              'Atur postingan ke 24 jam, dan besoknya hilang dari feed. Balasannya masuk ke pesanmu, dan hanya kamu yang melihat siapa yang menyukainya.',
              'Quote sebuah postingan: letaknya di bawah kata-katamu, dengan nama penulisnya tetap ada.',
              'Tulis sampai sepuluh postingan sekaligus. Semuanya jadi satu utas.',
              'Tinggalkan postingan yang belum selesai. Sampai 50 draf tersimpan di browser.',
              'Sematkan satu postingan di atas profilmu.',
              'Arsipkan postingan supaya tidak tampil di profil. Restore mengembalikannya lengkap dengan suka dan balasannya.',
              'Biarkan postingan lama masuk arsip sendiri, setelah 30 hari, 90 hari, atau setahun.',
              'Lihat siapa yang menyukai, me-repost, atau meng-quote postingan.',
              'Ubah siapa yang boleh membalas, juga setelah kamu memposting.',
            ],
          },
          {
            name: 'Feed',
            lines: [
              'Buat feed dari paling banyak lima topik dan 50 orang. Kamu bisa punya 20 feed.',
              'Jadikan feed publik, dan orang lain bisa menambahkannya.',
              'Taruh sampai lima feed berdampingan di layar lebar, lalu geser ke kiri atau kanan.',
            ],
          },
          {
            name: 'Insights',
            lines: [
              'Lihat seberapa sering postinganmu dilihat dalam 7, 30, atau 90 hari terakhir.',
              'Lihat di mana orang menemukannya, misalnya di For you, Search, atau profilmu.',
              'Buka angka untuk satu postingan saja.',
            ],
          },
          {
            name: 'Komunitas dan acara',
            lines: [
              'Komunitas bisa punya acara sendiri, dengan anggota yang diundang, reaksi, dan komentar.',
              'Admin bisa mengeluarkan postingan, atau memblokir seseorang dengan alasannya.',
              'Pilih acaranya untuk kampus mana saja, dan lihat satu kampus sekaligus.',
              'Pengingat di Activity sehari sebelum acara yang kamu ikuti.',
            ],
          },
          {
            name: 'Akunmu',
            lines: [
              'Dengan akun privat, kamu menerima atau menolak setiap orang yang ingin mengikutimu.',
              'Tema bisa mengikuti perangkatmu.',
              'Hapus akun di Settings. Langsung tersembunyi, dan hilang setelah 30 hari. Sebelum itu kamu masih bisa kembali.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            name: 'Membaca',
            lines: [
              'Setiap layar digambar ulang untuk HP, tablet, dan komputer, terang dan gelap.',
              'For you belajar dari balasan, orang yang kamu ikuti, dan yang sudah kamu lihat.',
              'Why you see this menjelaskan bagaimana sebuah postingan masuk ke For you.',
              'Tombol kembali membawamu ke tempat yang sama di daftar.',
              'Feed berlanjut dengan postingan lama kalau yang baru sudah habis kamu baca.',
              'Foto dimuat sesuai ukuran layarmu.',
            ],
          },
          {
            name: 'Pencarian dan Activity',
            lines: [
              'Pencarian punya filter untuk fakultas, orang, dan waktu.',
              'Pencarian dimulai dengan topik yang sedang ditulis orang.',
              'Activity punya filter, dan menggabungkan suka untuk postingan yang sama.',
            ],
          },
          {
            name: 'Pesan',
            lines: [
              'Pesan punya angkanya sendiri untuk yang belum kamu baca.',
              'Percakapan panjang dimuat per bagian.',
              'Pesan yang gagal terkirim tetap ada di sana, dan bisa kamu kirim lagi.',
            ],
          },
          {
            name: 'Kalau ada yang salah',
            lines: [
              'Halaman yang gagal dimuat memberi tahu, dan menawarkan Try again.',
              'Satu baris memberi tahu kalau tidak ada internet.',
              'Aplikasi bertanya dulu sebelum komunitas privat jadi publik.',
            ],
          },
        ],
      },
      {
        kind: 'fixed',
        parts: [
          {
            lines: [
              'Kamu tetap masuk setelah jam pertama.',
              'Setelah masuk, kamu kembali ke tautan yang tadi kamu buka.',
              'Kata sandi baru mengeluarkan akunmu dari perangkat lain.',
              'Postingan privat dan yang diblokir tidak lagi muncul lewat repost.',
              'Postingan atau pesan yang dikirim ulang setelah koneksi putus tidak jadi dua.',
              'Jumlah suka, balasan, dan repost selalu benar.',
              'Urutan foto di postingan tidak berubah.',
              'Baris baru dihitung satu karakter dari 500.',
              'Video tidak lagi menyimpan lokasi pengambilannya.',
              'Waktu acara mengikuti jam kampus.',
              'Komunitas selalu punya paling sedikit satu admin.',
              'Email berisi kode dikirim lagi kalau percobaan pertama gagal.',
              'Halaman tidak lagi hilang sebentar saat sebuah jendela dibuka.',
            ],
          },
        ],
      },
      {
        kind: 'removed',
        parts: [
          {
            lines: [
              'Fox, asisten AI, beserta ringkasan utasnya.',
              'Paket berbayar. Semua yang ada di aplikasi gratis.',
              'Papan peringkat.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '1.0.0',
    date: '2026-06-03',
    title: 'Dibuka untuk semua mahasiswa BINUS',
    text: 'Uji coba tertutup selesai. Mulai hari ini, tidak ada yang butuh undangan.',
    slug: 'sunibgram-enters-beta',
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Beta: siapa pun dengan email @binus.ac.id bisa bergabung.',
              'Mahasiswa baru mengikuti beberapa orang dulu, supaya feed-nya tidak kosong.',
              'Halaman-halaman tentang Sunibgram ini.',
              'About this account menunjukkan kapan seseorang bergabung, dan apakah username-nya pernah diganti.',
              'Tekan foto profil untuk melihatnya lebih besar.',
              'Sampai empat foto di masukan yang kamu kirim.',
              'Fox, asisten AI yang menjawab pertanyaan dan meringkas utas panjang. Dihapus lagi di 2.0.0.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'Aplikasinya pas di layar HP, dengan bilah di bawah untuk halaman utama.',
              'Formulir pendaftaran yang lebih jelas.',
              'Privasi dan Ketentuan ditulis ulang.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '0.5.0',
    date: '2026-05-30',
    title: 'Tema terang, blokir, dan bisukan',
    text: 'Versi terbesar dari uji coba tertutup. Isinya Settings, dan lebih banyak cara untuk menjaga jarak.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Settings',
            lines: [
              'Tema terang di samping tema gelap.',
              'Akun privat: hanya pengikutmu yang melihat postinganmu.',
              'Blokir seseorang, dan mereka tidak bisa melihat postinganmu, mengikutimu, atau mengirim pesan.',
              'Bisukan seseorang, dan postingannya hilang dari feed-mu. Mereka tidak diberi tahu.',
              'Ganti kata sandi dengan kode dari emailmu.',
            ],
          },
          {
            name: 'Postingan',
            lines: [
              'Mention seseorang dengan @.',
              'Bagikan postingan ke chat, atau salin tautannya.',
              'Koleksi untuk postingan yang kamu simpan.',
              'Repost postingan yang punya polling.',
            ],
          },
          {
            name: 'Bagian lain',
            lines: [
              'Saran orang untuk diikuti di samping feed.',
              'Baca dokumen acara resmi tanpa mengunduhnya.',
              'Send feedback: laporkan kesalahan, atau minta sesuatu yang baru.',
              'Papan peringkat. Dihapus lagi di 2.0.0.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'Beberapa balasan dari satu orang tampil bersama sebagai utas.',
              'Potong gambar acara sebelum kamu simpan.',
              'Aplikasi bertanya dulu sebelum kamu menghapus acara.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '0.4.0',
    date: '2026-05-26',
    title: 'Activity, dan laporan',
    text: 'Sebelum versi ini, kamu harus mencari sendiri apakah ada yang membalas.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Activity memberi tahu soal suka, balasan, repost, dan pengikut baru.',
              'Laporkan postingan yang melanggar aturan.',
              'Halaman berisi pengikut seseorang, dan siapa yang mereka ikuti.',
              'Fakultas di samping nama.',
              'Hashtag dan acara populer di samping feed.',
              'Postingan di dalam acara, untuk tanya jawab.',
              'Daftar khusus acara yang kamu ikuti.',
              'Ubah atau hapus acaramu sendiri.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'Feed dan balasan terus dimuat selagi kamu menggulir.',
              'Aplikasi bertanya dulu sebelum kamu menghapus postingan.',
              'Tombol di bawah postingan lebih besar.',
            ],
          },
        ],
      },
      { kind: 'fixed', parts: [{ lines: ['Beberapa kesalahan di repost dan polling.', 'Kamu tidak lagi keluar sendiri tanpa alasan.'] }] },
    ],
  },
  {
    number: '0.3.0',
    date: '2026-05-22',
    title: 'Polling, dan pilihan siapa yang membalas',
    text: 'Versi ini soal postingan, dan siapa yang boleh menjawabnya.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Polling dengan dua sampai empat pilihan. Kamu yang menentukan berapa lama dibuka.',
              'Pilih siapa yang boleh membalas postingan.',
              'Feed khusus fakultasmu, dan satu untuk komunitasmu.',
              'Aturan untuk komunitas, di halaman About-nya.',
            ],
          },
        ],
      },
      { kind: 'better', parts: [{ lines: ['Urutan postingan yang baru di For you.', 'Semua balasan postingan di satu halaman.'] }] },
    ],
  },
  {
    number: '0.2.0',
    date: '2026-05-19',
    title: 'Pesan, komunitas, dan acara',
    text: 'Versi yang membuatnya lebih dari sekadar feed.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Pesan',
            lines: [
              'Chat dengan satu orang atau grup.',
              'Foto, video, GIF, dan pesan suara.',
              'Balas satu pesan tertentu, dan ubah atau hapus pesanmu sendiri.',
              'Lihat saat seseorang sedang mengetik, dan apakah pesanmu sudah dibaca.',
            ],
          },
          {
            name: 'Komunitas',
            lines: [
              'Buat komunitas, pilih kategorinya, lalu jadikan publik atau privat.',
              'Terima atau tolak yang ingin bergabung ke komunitas privat.',
              'Beri anggota sebuah peran, atau keluarkan mereka.',
            ],
          },
          {
            name: 'Acara',
            lines: [
              'Tambahkan acara dengan tempat, waktu mulai, dan waktu selesai.',
              'Acara resmi dengan dokumen yang diperiksa admin.',
            ],
          },
        ],
      },
      { kind: 'better', parts: [{ lines: ['Teks pesan dienkripsi di database kami.'] }] },
    ],
  },
  {
    number: '0.1.0',
    date: '2026-05-12',
    title: 'Versi pertama yang jalan',
    text: 'Lima belas hari setelah baris kode pertama, beberapa dari kami bisa masuk dan memposting.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Akun dengan email BINUS dan sebuah kode. Kode juga menolongmu kalau lupa kata sandi.',
              'Postingan dengan foto, yang bisa kamu ubah dan hapus.',
              'Balasan, suka, simpan, dan repost.',
              'Profil dengan foto, banner, dan bio sampai 160 karakter.',
              'Saling mengikuti, dengan feed khusus orang yang kamu ikuti.',
              'Cari orang, postingan, dan komunitas.',
            ],
          },
        ],
      },
    ],
  },
];
