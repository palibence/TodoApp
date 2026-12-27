import { http } from "./http";

export interface Todo {
  id: string;
  title: string;
  description: string | null;
  completed: boolean;
  created_at: string;
  updated_at: string;
}

export interface CreateTodoRequest {
  title: string;
  description?: string;
}

export interface UpdateTodoRequest {
  title?: string;
  description?: string | null;
  completed?: boolean;
}

export async function createTodo(body: CreateTodoRequest): Promise<Todo> {
  const { data } = await http.post<Todo>("/todos", body);
  return data;
}

export async function listTodos(): Promise<Array<Todo>> {
  const { data } = await http.get<Array<Todo>>("/todos");
  return data;
}

export async function findTodoById(id: string): Promise<Todo> {
  const { data } = await http.get<Todo>(`/todos/${id}`);
  return data;
}

export async function updateTodo(id: string, body: UpdateTodoRequest): Promise<Todo> {
  const { data } = await http.patch<Todo>(`/todos/${id}`, body);
  return data;
}

export async function deleteTodo(id: string): Promise<void> {
  await http.delete<void>(`/todos/${id}`);
}
