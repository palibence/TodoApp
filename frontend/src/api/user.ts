import { clearSession } from "./auth";
import { http } from "./http";

export interface RegisterRequest {
  username: string;
  name: string;
  password: string;
}

export interface LoginRequest {
  username: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  user: User;
}

export interface User {
  id: string;
  username: string;
  name: string;
}

export async function register(body: RegisterRequest): Promise<User> {
  const { data } = await http.post<User>("/auth/register", body);
  return data;
}

export async function login(body: LoginRequest): Promise<LoginResponse> {
  const { data } = await http.post<LoginResponse>("/auth/login", body);
  return data;
}

export async function current_user(): Promise<User> {
  const { data } = await http.get<User>("/auth/me");
  return data;
}

export async function logout(): Promise<void> {
  await http.post<void>("/auth/logout");
  clearSession();
}
