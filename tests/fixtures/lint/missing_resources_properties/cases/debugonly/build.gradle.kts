plugins {
    id("com.android.application")
}

android {
    namespace = "test.debugonly"
    compileSdk = 36
    androidResources {
        // Never run: AGP itself fails the build when resources.properties is missing.
        if (System.getenv("NEVER_SET_ANYWHERE") != null) {
            generateLocaleConfig = true
        }
    }
}
