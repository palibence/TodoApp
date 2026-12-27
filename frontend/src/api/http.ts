import type { AxiosError, AxiosInstance } from "axios";
import axios from "axios";
import { clearSession, getSession } from "./auth";

export const http: AxiosInstance = axios.create({
  baseURL: import.meta.env.VITE_API_BASE ?? "/api",
  timeout: 15_000,
  headers: {
    "Content-Type": "application/json",
  },
});

http.interceptors.request.use((config) => {
  const session = getSession();
  if (session?.token) {
    config.headers.set("Authorization", `Bearer ${session.token}`);
  }
  return config;
});

let onUnauthorized: (() => void) | null = null;
export function setUnauthorizedHandler(fn: () => void) {
  onUnauthorized = fn;
}

http.interceptors.response.use(
  res => res,
  (err: AxiosError) => {
    const status = err.response?.status;
    if (status === 401) {
      clearSession();
      onUnauthorized?.();
    }
    const data = err.response?.data as { message?: string; error?: string } | undefined;
    const message = data?.message ?? data?.error ?? (status
      ? `${status} ${err.response?.statusText ?? ""}`.trim()
      : err.message);
    return Promise.reject(Object.assign(err, { message }));
  },
);
