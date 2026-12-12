import { beforeEach, describe, expect, it } from "vitest";
import { eyesCursor, noteCursor } from "./eyesCursor.svelte";

describe("noteCursor: hanya geseran yang terlihat di mata yang diteruskan", () => {
  beforeEach(() => {
    eyesCursor.x = 100;
    eyesCursor.y = 100;
    eyesCursor.movedAt = 0;
  });

  it("mengabaikan geseran kecil", () => {
    expect(noteCursor({ x: 103, y: 98 }, 5000)).toBe(false);
    expect(eyesCursor.x).toBe(100);
    expect(eyesCursor.y).toBe(100);
    expect(eyesCursor.movedAt).toBe(0);
  });

  it("meneruskan geseran yang cukup jauh", () => {
    expect(noteCursor({ x: 140, y: 100 }, 5000)).toBe(true);
    expect(eyesCursor.x).toBe(140);
    expect(eyesCursor.movedAt).toBe(5000);
  });

  it("geseran pelan yang menumpuk akhirnya terlihat", () => {
    // Dibandingkan dengan posisi yang tersimpan, bukan dengan bacaan sebelumnya.
    expect(noteCursor({ x: 102, y: 100 }, 1000)).toBe(false);
    expect(noteCursor({ x: 104, y: 100 }, 1100)).toBe(false);
    expect(noteCursor({ x: 106, y: 100 }, 1200)).toBe(true);
  });

  it("waktu gerak terakhir diperbarui paling sering tiap seperempat detik", () => {
    noteCursor({ x: 200, y: 100 }, 10_000);
    expect(eyesCursor.movedAt).toBe(10_000);
    noteCursor({ x: 260, y: 100 }, 10_100);
    expect(eyesCursor.x).toBe(260);
    expect(eyesCursor.movedAt).toBe(10_000);
    noteCursor({ x: 320, y: 100 }, 10_300);
    expect(eyesCursor.movedAt).toBe(10_300);
  });
});
