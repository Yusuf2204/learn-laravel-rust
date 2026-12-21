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

export type BillingCycle = 'monthly' | 'yearly';
export type SubscriptionStatus = 'active' | 'paused' | 'cancelled';

export interface Subscription {
    id: number;
    category_id: number;
    name: string;
    amount: number;
    billing_cycle: BillingCycle;
    next_billing_date: string;
    status: SubscriptionStatus;
    notes: string | null;
    category?: Category;
    created_at: string;
    updated_at: string;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface User {
    id: number;
    name: string;
    email: string;
}
