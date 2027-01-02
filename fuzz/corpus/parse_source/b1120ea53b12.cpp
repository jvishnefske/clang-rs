
        enum Explicit {
            AA = 1,
            AB = 2,
            AC = 3,
        };

        typedef enum B {
            CA,
            CB,
            CC,
        } B;

        typedef enum {
            DA,
            DB,
            DC,
        } C;

        enum D {
            EA,
            EB,
            EC,
        };

        typedef enum D D;

        typedef enum E* OpaqueE;
    