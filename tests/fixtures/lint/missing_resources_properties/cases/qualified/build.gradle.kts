plugins {
    id("com.android.application")
}

android {
    namespace = "test.qualified"
    compileSdk = 36
    if (System.getenv("NEVER_SET_ANYWHERE") != null) {
        androidResources.generateLocaleConfig = true
    }
}
