export type WasmBuild = "relaxed" | "simd" | "basic";

export interface KDSpeakEngine {
  readonly sampleRate: number;
  speed: number;
  volume: number;
  expressiveness: number;
  synthesize(text: string): Float32Array;
  sentenceCount(text: string): number;
  speakSentence(text: string, index: number): Float32Array;
  sentencePause(text: string, index: number): number;
  phonemes(text: string): string;
  skippedWords(text: string): string[];
  addWord(word: string, sinhala: string): void;
  removeWord(word: string): void;
  lexiconJson(): string;
  loadLexicon(json: string): number;
  free(): void;
}

export interface LoadOptions {
  model: BufferSource;
  config: string;
  wasmBase?: string;
}

export interface SpeakOptions {
  speed?: number;
  volume?: number;
  expressiveness?: number;
  onChunk?: (audio: Float32Array, pauseMs: number) => void;
}

export declare function pickBuild(): WasmBuild;
export declare function createEngine(options: LoadOptions): Promise<KDSpeakEngine>;
export declare function createWorkerClient(workerUrl?: string): {
  load(model: BufferSource | string, config: string): void;
  speak(text: string, options?: SpeakOptions): void;
  addWord(word: string, sinhala: string): void;
  removeWord(word: string): void;
  stop(): void;
  terminate(): void;
  onMessage(handler: (message: unknown) => void): void;
};
