import { describe, expect, it } from "vitest";
import { meetingLink, type CalEvent } from "../lib/calendar";
import { normalize } from "../lib/settings";
import { dueMeetings } from "./alerts";

describe("pengingat rapat", () => {
  it("menemukan tautan rapat di isian acara", () => {
    expect(meetingLink("", "Ruang 3", "Gabung: https://us02web.zoom.us/j/123456?pwd=abc. Sampai jumpa")).toBe(
      "https://us02web.zoom.us/j/123456?pwd=abc",
    );
    expect(meetingLink(undefined, "https://meet.google.com/abc-defg-hij")).toBe("https://meet.google.com/abc-defg-hij");
    expect(meetingLink('<a href="https://teams.microsoft.com/l/meetup-join/19">Join</a>')).toBe(
      "https://teams.microsoft.com/l/meetup-join/19",
    );
    expect(meetingLink("https://contoh.com/zoom.us/j/1", "Kantor")).toBe("");
  });

  it("mengingatkan acara yang mulai dalam 5 menit, sekali saja", () => {
    const now = Date.UTC(2026, 11, 11, 8, 0);
    const ev = (id: string, minutes: number, allDay = false): CalEvent => ({
      id,
      title: id,
      start: now + minutes * 60_000,
      end: now + 3_600_000,
      allDay,
      location: "",
      link: "",
    });
    const list = [ev("segera", 4), ev("baru mulai", -0.5), ev("masih lama", 30), ev("sudah lewat", -10), ev("seharian", 1, true)];
    expect(dueMeetings(list, now, new Set()).map((e) => e.id)).toEqual(["segera", "baru mulai"]);
    expect(dueMeetings(list, now, new Set(["segera"])).map((e) => e.id)).toEqual(["baru mulai"]);
  });
});

describe("pengaturan poni", () => {
  it("posisi dan sembunyi otomatis yang rusak dibetulkan", () => {
    expect(normalize({ notchPos: 5, autoHide: "x" })).toMatchObject({ notchPos: 1, autoHide: "covered" });
    expect(normalize({ notchPos: "kiri" })).toMatchObject({ notchPos: 0.5 });
    expect(normalize({})).toMatchObject({ notchPos: 0.5, autoHide: "covered", winNotifications: true });
  });
});
