
        class Class {
            Class(int) { }
            explicit Class(const Class&) = default;
            Class() { }
            explicit Class(Class&&) = default;
        };
    