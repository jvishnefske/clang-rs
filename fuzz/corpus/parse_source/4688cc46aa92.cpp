
        typedef int Integer;
        typedef Integer IntegerTypedef;
        typedef IntegerTypedef IntegerTypedefTypedef;

        typedef int* IntegerPointer;

        typedef int Function(int, float, double);
        typedef int (*FunctionPointer)(int a, float b, double c, ...);

        enum E { EA, EB, EC };
        typedef enum E Enum;
        typedef Enum EnumTypedef;

        struct S { int s; };
        typedef struct S Struct;
        typedef Struct StructTypedef;

        union U { int us; float uf; };
        typedef union U Union;
        typedef Union UnionTypedef;

        typedef enum E EArray[4];
        typedef struct S SArray[4];
        typedef union U UArray[4];

        typedef enum Enum_* OpaqueEnum;
        typedef struct Struct_* OpaqueStruct;
        typedef Union_* OpaqueUnion;
    