
        int add(float a, float b) { return a + b; }
        template <typename T> void f() { T::U dependent; }
        struct Integer { int i; }; Integer integer_value = { i: 0 };
    