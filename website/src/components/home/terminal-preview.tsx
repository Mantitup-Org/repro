"use client";

import { motion } from "framer-motion";

import { useState } from "react";
import { ExamplePicker } from "./example-picker";
import { bookingOutput, scanCaption, scanOutput } from "@/data/terminal";
import type { TerminalTone } from "@/types/terminal";
import { Container } from "@/components/ui/container";
import { ease } from "@/lib/motion";

const tones: Record<TerminalTone, string> = {
  plain: "text-terminal-text",
  muted: "text-terminal-muted",
  ok: "text-terminal-ok",
  accent: "text-accent",
  error: "text-terminal-error",
  strong: "font-semibold text-white",
};

/** The hero terminal types out the selected example as it comes into view. */
export function TerminalPreview() {
  const [python, setPython] = useState(true);
  return (
    <section id="scan" className="scroll-mt-5">
      <Container>
        <div className="mb-5 flex justify-center">
          <ExamplePicker python={python} onChange={setPython} />
        </div>
        <motion.figure
          initial={{ opacity: 0, y: 40, scale: 0.98 }}
          whileInView={{ opacity: 1, y: 0, scale: 1 }}
          viewport={{ once: true, margin: "-80px" }}
          transition={{ duration: 0.8, ease }}
          className="[container-type:inline-size] flex flex-col overflow-hidden rounded-xl border border-terminal-line bg-terminal lg:aspect-video"
        >
          <div className="flex h-11 flex-none items-center gap-2 border-b border-terminal-line px-3 sm:px-5">
            <span className="size-3 rounded-full bg-terminal-line" />
            <span className="size-3 rounded-full bg-terminal-line" />
            <span className="size-3 rounded-full bg-terminal-line" />
            <figcaption className="font-mono text-[10px] uppercase text-terminal-muted sm:ml-3 sm:text-code">
              {python ? "repro reduce · examples/bookings" : scanCaption}
            </figcaption>
          </div>
          <motion.pre
            key={String(python)}
            initial="hidden"
            whileInView="shown"
            viewport={{ once: true, margin: "-120px" }}
            variants={{ hidden: {}, shown: { transition: { staggerChildren: 0.11, delayChildren: 0.4 } } }}
            className="min-h-0 max-md:max-h-96 flex-1 overflow-auto whitespace-pre-wrap p-[clamp(1rem,2.6cqw,2.25rem)] font-mono text-[clamp(0.75rem,1.36cqw,1.0625rem)] leading-[1.55] [overflow-wrap:anywhere]"
          >
            {(python ? bookingOutput : scanOutput).map(({ tone, text }, index) => (
              <motion.div
                key={index}
                className={tones[tone]}
                variants={{ hidden: { opacity: 0, x: -6 }, shown: { opacity: 1, x: 0 } }}
                transition={{ duration: 0.25 }}
              >
                {text || " "}
              </motion.div>
            ))}
            <motion.span
              aria-hidden
              className="mt-1 inline-block h-[1.1em] w-[0.6em] translate-y-[0.2em] bg-terminal-text"
              animate={{ opacity: [1, 1, 0, 0] }}
              transition={{ duration: 1.1, repeat: Infinity, times: [0, 0.5, 0.5, 1] }}
            />
          </motion.pre>
        </motion.figure>
      </Container>
    </section>
  );
}
