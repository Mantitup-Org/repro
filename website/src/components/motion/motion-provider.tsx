"use client";

import { MotionConfig } from "framer-motion";
import type { ReactNode } from "react";

/** Turns movement off for people who ask their system for reduced motion. */
export function MotionProvider({ children }: { children: ReactNode }) {
  return <MotionConfig reducedMotion="user">{children}</MotionConfig>;
}
