import type { Mood } from "../mood";

/** Keadaan gerak yang dibagikan ke gambar tiap maskot. Titik gantung ada di (0, 0). */
export interface Rig {
  /** Waktu berjalan, detik. */
  t: number;
  /** Arah pandang, -1..1. */
  look: { x: number; y: number };
  /** Kelopak mata, 1 = terbuka. */
  open: number;
  mood: Mood;
  /** Kursor sedang menyentuh maskot. */
  hover: boolean;
  /** Panjang benang / jarak turun dari tepi poni. */
  L: number;
  /** Sayap atau lengan terbuka, 0..1. */
  wing: number;
  /** Semangat (musik, senang), 0..1. */
  kick: number;
  /** Sudut ayunan badan (radian), untuk ekor dan kaki yang tertinggal. */
  swing: number;
  /** Laju ayunan (radian/detik). */
  spin: number;
}

/** Ukuran tiap maskot: jarak pusat badan dari titik gantung, setengah lebar/tinggi area sentuh, dan panjang bandul. */
export interface Spec {
  rest: number;
  hw: number;
  hh: number;
  /** Jarak pusat badan dari ujung benang/tangan. */
  body: number;
  /** Tanpa ayunan bandul (melayang). */
  float?: boolean;
  /** Kata yang diucapkan saat disapa. */
  says: string[];
}

export const SPECS: Record<string, Spec> = {
  spider: { rest: 24, hw: 19, hh: 17, body: 15, says: ["Hai!", "Wush!", "Halo dari atas", "Jaring siap!"] },
  cat: { rest: 0, hw: 19, hh: 28, body: 27, says: ["Meong", "Purr...", "Meong?", "Elus lagi"] },
  bat: { rest: 0, hw: 18, hh: 24, body: 24, says: ["Cit cit!", "Hoaam", "Cit!", "Siapa itu?"] },
  robot: { rest: 0, hw: 19, hh: 32, body: 32, says: ["Bip bup", "Halo, manusia", "Siap!", "Bip?"] },
  ghost: { rest: 0, hw: 21, hh: 20, body: 20, float: true, says: ["Bu!", "Hihihi", "Kaget ya?", "Huu..."] },
};
