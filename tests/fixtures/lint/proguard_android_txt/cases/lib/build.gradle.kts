plugins {
    id("com.android.library")
}

android {
    namespace = "test.lib"
    compileSdk = 36
    buildTypes {
        release {
            if (System.getenv("NEVER_SET_ANYWHERE") != null) {
                proguardFiles(getDefaultProguardFile("proguard-android.txt"))
            }
        }
    }
}
