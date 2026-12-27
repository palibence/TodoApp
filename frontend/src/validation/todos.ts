import * as v from "valibot";

const titleSchema = v.pipe(
  v.string(),
  v.trim(),
  v.minLength(1, "Title is required"),
  v.maxLength(32, "Title must be at most 32 characters"),
);

const descriptionSchema = v.pipe(
  v.string(),
  v.maxLength(5000, "Description must be at most 5000 characters"),
);

export const CreateTodoSchema = v.object({
  title: titleSchema,
  description: v.optional(descriptionSchema),
});

export const UpdateTodoSchema = v.object({
  title: v.optional(titleSchema),
  description: v.optional(v.nullable(descriptionSchema)),
});
