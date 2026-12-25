export interface Env { DB: D1Database; RATE_LIMIT_SECRET: string; } export const API_VERSION=1; export const SCORE_VERSION=1; export const CATEGORIES=["overall","single_core","multi_core","fp32","fp64","avx","fma","memory_read","memory_write","memory_latency"] as const; export type Category=typeof CATEGORIES[number]; export type BellaScore=Record<Category,number|null>;

