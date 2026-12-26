
        union A {
            int ai;
            float af;
        };

        typedef union B {
            int bi;
            float bf;
        } B;

        typedef union {
            int ci;
            float cf;
        } C;

        union D {
            int di;
            float df;
        };

        typedef union D D;

        typedef union E* OpaqueE;
    