
        void a(int i) { }
        void a(float f) { }
        template <typename T> void b(T t) { a(t); }
    