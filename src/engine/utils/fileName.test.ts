/// <reference types="vitest/globals" />
import {
  baseName,
  displayFileName,
  isInsideFolder,
  parentFolder,
  splitForMiddleTruncation,
} from "./fileName";

test("extension is hidden or shown, never doubled", () => {
  expect(displayFileName("IMG_0042.HEIC", "heic", false)).toBe("IMG_0042");
  expect(displayFileName("IMG_0042.HEIC", "heic", true)).toBe("IMG_0042.HEIC");
  expect(displayFileName("archive.tar.gz", "gz", false)).toBe("archive.tar");
  expect(displayFileName(".jpg", "jpg", false)).toBe(".jpg");
  expect(displayFileName("noext", "", false)).toBe("noext");
});

test("long names keep their distinguishing end", () => {
  expect(splitForMiddleTruncation("short-name")).toEqual(["short-name", ""]);
  const [head, tail] = splitForMiddleTruncation("selective-focus-shot-of-red-berries-0042");
  expect(tail).toBe("rries-0042");
  expect(head + tail).toBe("selective-focus-shot-of-red-berries-0042");
});

test("paths split on the separators of the system they come from", () => {
  expect(parentFolder("/Users/me/a.jpg")).toBe("/Users/me");
  expect(parentFolder("C:\\Users\\me\\a.jpg")).toBe("C:\\Users\\me");
  expect(parentFolder("D:\\a.jpg")).toBe("D:\\");
  expect(baseName("/Users/me/odd\\name.jpg")).toBe("odd\\name.jpg");
  expect(baseName("\\\\nas\\photos\\Trips\\")).toBe("Trips");
  expect(baseName("D:\\")).toBe("D:");
});

test("a folder contains only what is below it", () => {
  expect(isInsideFolder("/Photos/2024/a.jpg", "/Photos")).toBe(true);
  expect(isInsideFolder("/Photos 2/a.jpg", "/Photos")).toBe(false);
  expect(isInsideFolder("/Photos", "/Photos")).toBe(false);
  expect(isInsideFolder("D:\\Trips\\a.jpg", "D:\\")).toBe(true);
  expect(isInsideFolder("C:\\Photos 2\\a.jpg", "C:\\Photos")).toBe(false);
});
