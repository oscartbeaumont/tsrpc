import type { Rpc } from "./bindings";

type UnionToIntersection<U> = (U extends any ? (k: U) => void : never) extends (k: infer I) => void ? I : never;
type RpcKeys = keyof UnionToIntersection<Rpc>;

type ExtractInput<T> = T extends { Input: infer I } ? I : never;
type ExtractOutput<T> = T extends { Output: infer O } ? O : never;

export type Input<K extends RpcKeys> = ExtractInput<Extract<Rpc, Record<K, any>>[K]>;
export type Output<K extends RpcKeys> = ExtractOutput<Extract<Rpc, Record<K, any>>[K]>;

export function call<K extends RpcKeys>(key: K, input: Input<K>): Promise<Output<K>> {
  // TODO: Implement internals
  throw new Error("Not implemented");
}

const result: Promise<string> = call("Echo", "bruh");
const result2: Promise<string> = call("Echo", 42);
const result3: Promise<null> = call("LogOnServer", "Some Message");
