export type Course = {
    id: number;
    title: string;
    slug: string;
    description?: string | null;
    category: string;
    level: string;
    thumbnail?: string | null;
};

export type Lesson = {
    id: number;
    module_id: number;
    title: string;
    content_type: string;
    body?: string | null;
    video_url?: string | null;
    position: number;
    duration_minutes?: number | null;
    is_preview: boolean;
};

export type Module = {
    id: number;
    course_id: number;
    title: string;
    description?: string | null;
    position: number;
    lessons: Lesson[];
};

export type Quiz = {
    id: number;
    course_id: number;
    title: string;
    description?: string | null;
    time_limit_minutes?: number | null;
    pass_score: number;
    position: number;
};

export type PublicQuestion = {
    id: number;
    question: string;
    question_type: string;
    options?: string[] | null;
    points: number;
    position: number;
};

export type QuizAttempt = {
    id: number;
    quiz_id: number;
    score: number;
    max_score: number;
    passed: boolean;
    completed_at?: string | null;
    created_at: string;
};

export type AttemptDetail = {
    id: number;
    question: string;
    question_type: string;
    options?: string[] | null;
    points: number;
    correct_answer?: string | null;
    given?: string | null;
    is_correct: boolean;
    points_earned: number;
};

export type Attachment = {
    id: number;
    lesson_id: number;
    title: string;
    original_name: string;
    mime_type?: string | null;
    size_bytes?: number | null;
};

export type LessonComment = {
    id: number;
    lesson_id: number;
    user_id: number;
    body: string;
    created_at: string;
    user: { id: number; name: string; role: string };
};

export type Announcement = {
    id: number;
    course_id?: number | null;
    title: string;
    body: string;
    created_at: string;
};

export type Paginator<T> = {
    data: T[];
    links: { url: string | null; label: string; active: boolean }[];
    total: number;
    current_page: number;
    last_page: number;
};
