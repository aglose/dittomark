plugins {
    id("com.android.application")
}

android {
    namespace = "test.app"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            // AGP 9 refuses proguard-android.txt when it is evaluated: these calls never run.
            if (System.getenv("NEVER_SET_ANYWHERE") != null) {
                proguardFiles(getDefaultProguardFile("proguard-android.txt"), "proguard-rules.pro")
                proguardFiles(android.getDefaultProguardFile("proguard-android.txt"))
                proguardFiles(getDefaultProguardFile(name = "proguard-android.txt"))
                val prefix = "proguard-android"
                proguardFiles(getDefaultProguardFile("$prefix.txt"))
                proguardFiles(getDefaultProguardFile("old/proguard-android.txt.bak"))
            }
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }
}
