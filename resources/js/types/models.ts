export interface Category {
    id: number;
    name: string;
    slug: string;
    color: string | null;
    created_at: string;
    updated_at: string;
}

export interface Expense {
    id: number;
    category_id: number;
    title: string;
    amount: number;
    spent_at: string;
    notes: string | null;
    category?: Category;
    created_at: string;
    updated_at: string;
}
