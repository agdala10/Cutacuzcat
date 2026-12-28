plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "org.agdala.cutacuscat"
    compileSdk = 35

    defaultConfig {
        applicationId = "org.agdala.cutacuscat"
        minSdk = 26
        targetSdk = 35
        versionCode = 10
        versionName = "0.1.10"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        create("release") {
            val ks = System.getenv("CUTACUSCAT_KEYSTORE") ?: ""
            if (ks.isNotBlank()) {
                storeFile = file(ks)
                storePassword = System.getenv("CUTACUSCAT_STORE_PASS")
                keyAlias = System.getenv("CUTACUSCAT_KEY_ALIAS")
                keyPassword = System.getenv("CUTACUSCAT_KEY_PASS")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            val ks = System.getenv("CUTACUSCAT_KEYSTORE") ?: ""
            if (ks.isNotBlank()) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    buildFeatures {
        viewBinding = true
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.constraintlayout:constraintlayout:2.1.4")
    implementation("androidx.recyclerview:recyclerview:1.3.2")
    implementation("androidx.swiperefreshlayout:swiperefreshlayout:1.1.0")
    implementation("androidx.webkit:webkit:1.11.0")
    implementation("com.google.code.gson:gson:2.11.0")
}
