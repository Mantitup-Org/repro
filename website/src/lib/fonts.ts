import { Manrope, Poppins } from "next/font/google";

/**
 * The primary font: body text, navigation and interface. Manrope is a
 * variable font, so the in-between weights of the type scale (510 and 590)
 * are available.
 */
export const manrope = Manrope({
  subsets: ["latin"],
  variable: "--font-manrope",
  display: "swap",
});

/** The secondary font: headings. */
export const poppins = Poppins({
  subsets: ["latin"],
  weight: ["500", "600"],
  variable: "--font-poppins",
  display: "swap",
});
