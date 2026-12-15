import java.util.EnumSet;

enum EnumClass {
    Variant1,
    Variant2,
    Variant3
}

public class Test {
    public static void main(String[] args) throws Exception {
        EnumSet<EnumClass> all = EnumSet.allOf(EnumClass.class);
        for (EnumClass v : all) {
            System.out.println(v);
        }
        EnumSet<EnumClass> none = EnumSet.noneOf(EnumClass.class);
        for (EnumClass v : none) {
            System.out.println(v);
        }
        EnumSet<EnumClass> ofOne = EnumSet.of(EnumClass.Variant2);
        for (EnumClass v : ofOne) {
            System.out.println(v);
        }
        EnumSet<EnumClass> ofTwo = EnumSet.of(EnumClass.Variant2, EnumClass.Variant3);
        for (EnumClass v : ofTwo) {
            System.out.println(v);
        }
        try {
            EnumSet.of(null);
        } catch(Throwable e) {
            System.out.println(e.getClass());
        }
    }
}
