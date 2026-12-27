import * as v from "valibot";

export const RegisterSchema = v.object({
  username: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(3, "Username must be at least 3 characters"),
    v.maxLength(32, "Username must be at most 32 characters"),
  ),
  name: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, "Name is required"),
    v.maxLength(100, "Name must be at most 100 characters"),
  ),
  password: v.pipe(
    v.string(),
    v.minLength(8, "Password must be at least 8 characters"),
    v.maxLength(128, "Password must be at most 128 characters"),
  ),
});

export const LoginSchema = v.object({
  username: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, "Username is required"),
    v.maxLength(32, "Username must be at most 32 characters"),
  ),
  password: v.pipe(
    v.string(),
    v.minLength(1, "Password is required"),
    v.maxLength(128, "Password must be at most 128 characters"),
  ),
});
