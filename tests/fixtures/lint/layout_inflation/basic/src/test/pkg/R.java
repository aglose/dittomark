package test.pkg;

/** What the build generates: lint resolves `R.layout.x` (and so the `inflate` calls) through it. */
public final class R {
    public static final class layout {
        public static final int params = 1;
        public static final int app_params = 2;
        public static final int plain_params = 3;
        public static final int child_params = 4;
        public static final int land_params = 5;
        public static final int missing = 6;
    }
    public static final class id {
        public static final int params = 7;
    }
}
