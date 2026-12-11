export const RELEASES = "https://github.com/Rianfirnanda/cilukba/releases/latest";

export interface UpdateInfo {
  version: string;
  /** false untuk versi tanpa instal: harus diunduh sendiri. */
  installable: boolean;
}
