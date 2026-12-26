
        int integer = 322;
        template <typename T, int I> void function() { }
        template <> void function<int, 322>() { }
    