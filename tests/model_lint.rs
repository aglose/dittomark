//! Integration tests for `.dittomark/model`-backed lint checks:
//! - `MissingPermission` in Gradle multi-module projects (merged project + AAR library manifests,
//!   `tools:node="remove"`, and safe fallback to silent when manifest info is absent/missing).
//! - `AppCompatResource` per-module transitive `Model::depends_on`.
//! - `CredentialDependency` via `Model::depends_on` + `Model::module_manifests` + `minSdk`.
//! - `AppBundleLocaleChanges` with Gradle `bundle { language { enableSplit = false } }` and
//!   partial-analysis suppression.
//! - `PictureInPictureIssue` detecting PiP activities merged from external AAR manifests.

use dittomark::config::Config;
use dittomark::engine::Engine;
use dittomark::model::{key, Artifact, Model, Module, MODEL_FILE};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dittomark-model-lint-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_file(root: &Path, rel: &str, content: &str) -> PathBuf {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&p, content).unwrap();
    p
}

#[test]
fn app_compat_resource_uses_model_depends_on_per_module() {
    let dir = temp_dir("appcompat-res");
    write_file(&dir, "settings.gradle.kts", "include(\":app\", \":plain\", \":unknown\")\n");
    write_file(&dir, "app/build.gradle.kts", "plugins { id(\"com.android.application\") }\n");
    write_file(&dir, "plain/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");
    write_file(&dir, "unknown/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");

    let menu = r#"<menu xmlns:android="http://schemas.android.com/apk/res/android"
    xmlns:app="http://schemas.android.com/apk/res-auto">
    <item
        android:id="@+id/a"
        android:showAsAction="always"
        app:actionViewClass="android.widget.SearchView" />
</menu>
"#;
    write_file(&dir, "app/src/main/res/menu/main.xml", menu);
    write_file(&dir, "app/src/main/res/menu-v14/main.xml", menu);
    write_file(&dir, "plain/src/main/res/menu/main.xml", menu);
    write_file(&dir, "unknown/src/main/res/menu/main.xml", menu);

    let model = Model {
        key: key::staleness_key(&dir),
        artifacts: vec![
            Artifact { coordinates: "androidx.appcompat:appcompat:1.7.0".into(), path: dir.join("appcompat.jar") },
            Artifact { coordinates: "org.jetbrains.kotlin:kotlin-stdlib:2.4.21".into(), path: dir.join("stdlib.jar") },
        ],
        modules: vec![
            Module {
                path: ":app".into(),
                dir: "app".into(),
                kind: Some("app".into()),
                classpaths: vec![("debugCompileClasspath".into(), vec![0, 1])],
                ..Module::default()
            },
            Module {
                path: ":plain".into(),
                dir: "plain".into(),
                kind: Some("lib".into()),
                classpaths: vec![("debugCompileClasspath".into(), vec![1])],
                ..Module::default()
            },
            Module {
                path: ":unknown".into(),
                dir: "unknown".into(),
                kind: Some("lib".into()),
                ..Module::default()
            },
        ],
        ..Model::default()
    };

    let mut cfg = Config::new(dir.clone());
    cfg.detekt_enabled = false;
    cfg.only = vec!["AppCompatResource".into()];
    cfg.model = Some(Arc::new(model));
    let run = Engine::new(cfg).run();
    let got: Vec<(String, u32, String)> = run
        .findings
        .iter()
        .map(|f| (run.files[f.file as usize].rel.clone(), f.line, f.msg.clone()))
        .collect();
    assert_eq!(
        got,
        vec![
            (
                "app/src/main/res/menu/main.xml".into(),
                5,
                "Should use `app:showAsAction` with the appcompat library with `xmlns:app=\"http://schemas.android.com/apk/res-auto\"`".into(),
            ),
            (
                "plain/src/main/res/menu/main.xml".into(),
                6,
                "Should use `android:actionViewClass` when not using the appcompat library".into(),
            ),
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn credential_dependency_uses_model_and_library_manifests() {
    let dir = temp_dir("cred-dep");
    write_file(&dir, "settings.gradle.kts", "include(\":app_bad\", \":app_ok_auth\", \":app_ok_min34\", \":app_ok_wear\", \":lib\")\n");
    for m in ["app_bad", "app_ok_auth", "app_ok_min34", "app_ok_wear"] {
        write_file(&dir, &format!("{m}/build.gradle.kts"), "plugins { id(\"com.android.application\") }\n");
        write_file(
            &dir,
            &format!("{m}/src/main/AndroidManifest.xml"),
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application android:label=\"App\" />\n</manifest>\n",
        );
    }
    write_file(&dir, "lib/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");
    write_file(
        &dir,
        "lib/src/main/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application />\n</manifest>\n",
    );
    let wear_aar_manifest = write_file(
        &dir,
        "aar-cache/wear/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <uses-feature android:name=\"android.hardware.type.watch\" />\n</manifest>\n",
    );

    let model = Model {
        key: key::staleness_key(&dir),
        artifacts: vec![
            Artifact { coordinates: "androidx.credentials:credentials:1.3.0".into(), path: dir.join("cred.jar") },
            Artifact { coordinates: "androidx.credentials:credentials-play-services-auth:1.3.0".into(), path: dir.join("cred-auth.jar") },
        ],
        lib_manifests: vec![Artifact { coordinates: "androidx.wear:wear:1.3.0".into(), path: wear_aar_manifest }],
        modules: vec![
            Module {
                path: ":app_bad".into(),
                dir: "app_bad".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                classpaths: vec![("debugCompileClasspath".into(), vec![0])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_ok_auth".into(),
                dir: "app_ok_auth".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                classpaths: vec![("debugCompileClasspath".into(), vec![0, 1])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_ok_min34".into(),
                dir: "app_ok_min34".into(),
                kind: Some("app".into()),
                min_sdk: Some(34),
                classpaths: vec![("debugCompileClasspath".into(), vec![0])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_ok_wear".into(),
                dir: "app_ok_wear".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                classpaths: vec![("debugCompileClasspath".into(), vec![0])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                ..Module::default()
            },
            Module {
                path: ":lib".into(),
                dir: "lib".into(),
                kind: Some("lib".into()),
                min_sdk: Some(24),
                classpaths: vec![("debugCompileClasspath".into(), vec![0])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
        ],
        ..Model::default()
    };

    let mut cfg = Config::new(dir.clone());
    cfg.detekt_enabled = false;
    cfg.only = vec!["CredentialDependency".into()];
    cfg.model = Some(Arc::new(model));
    let run = Engine::new(cfg).run();
    let got: Vec<(String, u32, u32, String)> = run
        .findings
        .iter()
        .map(|f| (run.files[f.file as usize].rel.clone(), f.line, f.col, f.msg.clone()))
        .collect();
    assert_eq!(
        got,
        vec![(
            "app_bad/src/main/AndroidManifest.xml".into(),
            2,
            5,
            "This app supports Android 13 and depends on `androidx.credentials:credentials`, and so should also depend on `androidx.credentials:credentials-play-services-auth`".into(),
        )]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn missing_permission_and_pip_and_locale_in_gradle_with_model() {
    let Some(cp) = std::env::var_os("DITTOMARK_TEST_LINT_CLASSPATH") else {
        println!("model_lint gradle semantic tests: skipped (DITTOMARK_TEST_LINT_CLASSPATH is not set)");
        return;
    };
    let cp_path = Path::new(&cp);

    let dir = temp_dir("gradle-sem");
    write_file(&dir, "settings.gradle.kts", "include(\":app\", \":lib\")\n");
    write_file(&dir, "app/build.gradle.kts", "plugins { id(\"com.android.application\") }\n");
    write_file(&dir, "lib/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");

    // :app declares ACCESS_NETWORK_STATE and removes VIBRATE (which the AAR declares).
    write_file(
        &dir,
        "app/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    xmlns:tools="http://schemas.android.com/tools">
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <uses-permission android:name="android.permission.VIBRATE" tools:node="remove" />
    <application android:label="App" />
</manifest>
"#,
    );
    // :lib declares BLUETOOTH (merged into :app).
    write_file(
        &dir,
        "lib/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.BLUETOOTH" />
</manifest>
"#,
    );
    // External AAR manifest declares CAMERA, VIBRATE, and a PiP activity.
    let aar_manifest = write_file(
        &dir,
        "aar-cache/camera-pip/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.CAMERA" />
    <uses-permission android:name="android.permission.VIBRATE" />
    <application>
        <activity android:name="com.lib.PipActivity" android:supportsPictureInPicture="true" />
    </application>
</manifest>
"#,
    );

    write_file(
        &dir,
        "app/src/main/java/test/pkg/AppCode.kt",
        r#"package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.app.PictureInPictureParams
import android.content.res.Configuration
import androidx.annotation.RequiresPermission
import java.util.Locale

object Api {
    @RequiresPermission("android.permission.ACCESS_NETWORK_STATE")
    fun needsNet() {}

    @RequiresPermission("android.permission.BLUETOOTH")
    fun needsBt() {}

    @RequiresPermission("android.permission.CAMERA")
    fun needsCamera() {}

    @RequiresPermission("android.permission.VIBRATE")
    fun needsVibrate() {}

    @RequiresPermission("android.permission.ACCESS_FINE_LOCATION")
    fun needsLoc() {}
}

class MyActivity : Activity() {
    fun useApis(config: Configuration) {
        Api.needsNet()
        Api.needsBt()
        try {
            Api.needsCamera()
        } catch (_: SecurityException) {}
        Api.needsVibrate()
        try {
            Api.needsLoc()
        } catch (_: SecurityException) {}
        enterPictureInPictureMode(PictureInPictureParams.Builder().build())
    }

    @SuppressLint("AppBundleLocaleChanges")
    fun suppressedLocale(config: Configuration) {
        config.setLocale(Locale.FRENCH)
    }

    fun realLocale(config: Configuration) {
        config.locale = Locale.GERMAN
    }
}
"#,
    );

    let model = Model {
        key: key::staleness_key(&dir),
        lib_manifests: vec![Artifact { coordinates: "com.lib:camera-pip:1.0.0".into(), path: aar_manifest.clone() }],
        modules: vec![
            Module {
                path: ":app".into(),
                dir: "app".into(),
                kind: Some("app".into()),
                min_sdk: Some(26),
                target_sdk: Some(33),
                project_deps: vec![":lib".into()],
                manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                ..Module::default()
            },
            Module {
                path: ":lib".into(),
                dir: "lib".into(),
                kind: Some("lib".into()),
                min_sdk: Some(26),
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
        ],
        ..Model::default()
    };
    write_file(&dir, MODEL_FILE, &model.write());

    let run_checks = |only: &[&str], with_model: bool| {
        let mut cfg = Config::new(dir.clone());
        cfg.detekt_enabled = false;
        cfg.only = only.iter().map(|s| s.to_string()).collect();
        cfg.read_classpath_file(cp_path);
        if with_model {
            cfg.model = Some(Arc::new(Model::parse(&std::fs::read_to_string(dir.join(MODEL_FILE)).unwrap()).unwrap()));
        }
        let run = Engine::new(cfg).run();
        run.findings
            .iter()
            .map(|f| (run.metas[f.rule as usize].id.to_string(), run.files[f.file as usize].rel.clone(), f.line, f.msg.clone()))
            .collect::<Vec<_>>()
    };

    // 1. MissingPermission with model library manifests:
    //    - needsNet (app manifest), needsBt (lib manifest), needsCamera (AAR manifest) => held!
    //    - needsVibrate (removed via tools:node="remove") and needsLoc (missing) => reported!
    let perm = run_checks(&["MissingPermission"], true);
    assert_eq!(perm.len(), 2, "expected VIBRATE + ACCESS_FINE_LOCATION, got: {perm:?}");
    assert!(perm.iter().any(|(_, _, line, msg)| *line == 34 && msg.contains("VIBRATE")), "{perm:?}");
    assert!(perm.iter().any(|(_, _, line, msg)| *line == 36 && msg.contains("ACCESS_FINE_LOCATION")), "{perm:?}");

    // 2. MissingPermission WITHOUT model: manifest half stays silent (zero over-reports!).
    let perm_no_model = run_checks(&["MissingPermission"], false);
    assert!(perm_no_model.is_empty(), "without model, manifest half must stay silent: {perm_no_model:?}");

    // 3. PictureInPictureIssue picks up supportsPictureInPicture="true" from the AAR library manifest!
    let pip = run_checks(&["PictureInPictureIssue"], true);
    assert_eq!(pip.len(), 1, "expected PiP finding from AAR manifest: {pip:?}");
    assert_eq!(pip[0].1, "app/src/main/AndroidManifest.xml");
    assert_eq!(pip[0].2, 5);

    // 4. AppBundleLocaleChanges in Gradle partial-analysis mode skips @SuppressLint on first call
    //    and reports the second unsuppressed assignment `config.locale = Locale.GERMAN`.
    let locale = run_checks(&["AppBundleLocaleChanges"], true);
    assert_eq!(locale.len(), 1, "expected second locale change reported: {locale:?}");
    assert_eq!(locale[0].2, 47);

    // 5. Adding `bundle { language { enableSplit = false } }` to app/build.gradle.kts clears it!
    write_file(
        &dir,
        "app/build.gradle.kts",
        "plugins { id(\"com.android.application\") }\nandroid { bundle { language { enableSplit = false } } }\n",
    );
    let locale_disabled = run_checks(&["AppBundleLocaleChanges"], true);
    assert!(locale_disabled.is_empty(), "bundle.language.enableSplit = false should silence: {locale_disabled:?}");

    // 6. Deleting the AAR manifest on disk makes MissingPermission fall back to silent!
    std::fs::remove_file(&aar_manifest).unwrap();
    let perm_missing_aar = run_checks(&["MissingPermission"], true);
    assert!(perm_missing_aar.is_empty(), "missing AAR manifest on disk must fall back to silent: {perm_missing_aar:?}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn query_permissions_needed_and_batch2_in_gradle_with_model() {
    let Some(cp) = std::env::var_os("DITTOMARK_TEST_LINT_CLASSPATH") else {
        println!("model_lint gradle batch2 tests: skipped (DITTOMARK_TEST_LINT_CLASSPATH is not set)");
        return;
    };
    let cp_path = Path::new(&cp);

    let dir = temp_dir("gradle-batch2");
    write_file(
        &dir,
        "settings.gradle.kts",
        "include(\":app_plain\", \":app_queries_aar\", \":app_query_all_aar\", \":lib_clear\")\n",
    );
    for m in ["app_plain", "app_queries_aar", "app_query_all_aar"] {
        write_file(&dir, &format!("{m}/build.gradle.kts"), "plugins { id(\"com.android.application\") }\n");
        write_file(
            &dir,
            &format!("{m}/src/main/AndroidManifest.xml"),
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <application android:label=\"App\" />\n</manifest>\n",
        );
    }
    write_file(&dir, "lib_clear/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");
    write_file(
        &dir,
        "lib_clear/src/main/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" />\n",
    );

    let aar_queries = write_file(
        &dir,
        "aar-cache/queries/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <queries><package android:name=\"com.example.other\" /></queries>\n</manifest>\n",
    );
    let aar_query_all = write_file(
        &dir,
        "aar-cache/query-all/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <uses-permission android:name=\"android.permission.QUERY_ALL_PACKAGES\" />\n</manifest>\n",
    );

    let query_kt = r#"package test.pkg

import android.content.Intent
import android.content.pm.PackageManager

fun query(pm: PackageManager, intent: Intent) {
    pm.getInstalledPackages(0)
    pm.queryIntentActivities(intent, 0)
}
"#;
    for m in ["app_plain", "app_queries_aar", "app_query_all_aar"] {
        write_file(&dir, &format!("{m}/src/main/java/test/pkg/QueryUse.kt"), query_kt);
    }

    // AudioManager: app_plain calls setCommunicationDevice with no clear anywhere;
    // app_queries_aar calls setCommunicationDevice and depends on :lib_clear which calls clearCommunicationDevice.
    let set_audio_kt = r#"package test.pkg

import android.media.AudioDeviceInfo
import android.media.AudioManager

fun startAudio(am: AudioManager, dev: AudioDeviceInfo) {
    am.setCommunicationDevice(dev)
}
"#;
    write_file(&dir, "app_plain/src/main/java/test/pkg/AudioUse.kt", set_audio_kt);
    write_file(&dir, "app_queries_aar/src/main/java/test/pkg/AudioUse.kt", set_audio_kt);
    write_file(
        &dir,
        "lib_clear/src/main/java/test/pkg/AudioClear.kt",
        "package test.pkg\nimport android.media.AudioManager\nfun stopAudio(am: AudioManager) { am.clearCommunicationDevice() }\n",
    );

    // Test sources in Gradle must be ignored for CustomSplashScreen / JavascriptInterface.
    write_file(
        &dir,
        "app_plain/src/test/java/test/pkg/TestOnly.kt",
        r#"package test.pkg

import android.app.Activity
import android.webkit.JavascriptInterface

class FakeSplashActivity : Activity() {
    @JavascriptInterface
    private fun testOnly() {}
}
"#,
    );

    let model = Arc::new(Model {
        key: key::staleness_key(&dir),
        lib_manifests: vec![
            Artifact { coordinates: "com.lib:queries:1.0.0".into(), path: aar_queries },
            Artifact { coordinates: "com.lib:query-all:1.0.0".into(), path: aar_query_all },
        ],
        modules: vec![
            Module {
                path: ":app_plain".into(),
                dir: "app_plain".into(),
                kind: Some("app".into()),
                min_sdk: Some(26),
                target_sdk: Some(33),
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_queries_aar".into(),
                dir: "app_queries_aar".into(),
                kind: Some("app".into()),
                min_sdk: Some(26),
                target_sdk: Some(33),
                project_deps: vec![":lib_clear".into()],
                manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                ..Module::default()
            },
            Module {
                path: ":app_query_all_aar".into(),
                dir: "app_query_all_aar".into(),
                kind: Some("app".into()),
                min_sdk: Some(26),
                target_sdk: Some(33),
                manifests: vec![("debugRuntimeClasspath".into(), vec![1])],
                ..Module::default()
            },
            Module {
                path: ":lib_clear".into(),
                dir: "lib_clear".into(),
                kind: Some("lib".into()),
                min_sdk: Some(26),
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
        ],
        ..Model::default()
    });

    let run_checks = |only: &[&str], with_model: bool| {
        let mut cfg = Config::new(dir.clone());
        cfg.detekt_enabled = false;
        cfg.only = only.iter().map(|s| s.to_string()).collect();
        cfg.read_classpath_file(cp_path);
        if with_model {
            cfg.model = Some(Arc::clone(&model));
        }
        let run = Engine::new(cfg).run();
        run.findings
            .iter()
            .map(|f| (run.metas[f.rule as usize].id.to_string(), run.files[f.file as usize].rel.clone(), f.line))
            .collect::<Vec<_>>()
    };

    // 1. QueryPermissionsNeeded with model library manifests:
    //    - app_plain: both getInstalledPackages (line 7) and queryIntentActivities (line 8) reported
    //    - app_queries_aar: AAR <queries> suppresses queryIntentActivities; getInstalledPackages (line 7) still reported
    //    - app_query_all_aar: AAR QUERY_ALL_PACKAGES suppresses both
    let qp = run_checks(&["QueryPermissionsNeeded"], true);
    assert_eq!(
        qp,
        vec![
            ("QueryPermissionsNeeded".into(), "app_plain/src/main/java/test/pkg/QueryUse.kt".into(), 7),
            ("QueryPermissionsNeeded".into(), "app_plain/src/main/java/test/pkg/QueryUse.kt".into(), 8),
            ("QueryPermissionsNeeded".into(), "app_queries_aar/src/main/java/test/pkg/QueryUse.kt".into(), 7),
        ]
    );

    // 2. QueryPermissionsNeeded WITHOUT model: must stay silent (AAR manifests unknown).
    let qp_no_model = run_checks(&["QueryPermissionsNeeded"], false);
    assert!(qp_no_model.is_empty(), "without model, QueryPermissionsNeeded must stay silent: {qp_no_model:?}");

    // 3. SetAndClearCommunicationDevice across modules: app_plain reports; app_queries_aar is cleared by :lib_clear.
    let comm = run_checks(&["SetAndClearCommunicationDevice"], true);
    assert_eq!(
        comm,
        vec![("SetAndClearCommunicationDevice".into(), "app_plain/src/main/java/test/pkg/AudioUse.kt".into(), 7)]
    );

    // 4. Gradle test sources (src/test/...) are ignored by CustomSplashScreen and JavascriptInterface.
    let test_only = run_checks(&["CustomSplashScreen", "JavascriptInterface"], true);
    assert!(test_only.is_empty(), "Gradle test sources should not report: {test_only:?}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn batch3_model_and_gradle_lint_checks() {
    let Some(cp) = std::env::var_os("DITTOMARK_TEST_LINT_CLASSPATH") else {
        println!("model_lint gradle batch3 tests: skipped (DITTOMARK_TEST_LINT_CLASSPATH is not set)");
        return;
    };
    let cp_path = Path::new(&cp);

    let dir = temp_dir("gradle-batch3");
    write_file(
        &dir,
        "settings.gradle.kts",
        "include(\":app_bad\", \":app_ok_aar\", \":app_ok_min28\", \":app_no_dep\", \":lib_check\")\n",
    );
    for m in ["app_bad", "app_ok_aar", "app_ok_min28", "app_no_dep"] {
        write_file(&dir, &format!("{m}/build.gradle.kts"), "plugins { id(\"com.android.application\") }\n");
    }
    write_file(&dir, "lib_check/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");
    write_file(
        &dir,
        "lib_check/src/main/AndroidManifest.xml",
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" />\n",
    );

    // Manifests:
    // - app_bad: SCHEDULE_EXACT_ALARM only (no USE_EXACT_ALARM, no POST_NOTIFICATIONS), bad watchface meta-data
    write_file(
        &dir,
        "app_bad/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" />
    <application android:label="Bad">
        <meta-data
            android:name="com.google.android.wearable.watchface.wearableConfigurationAction"
            android:value="com.example.OLD_CONFIG" />
    </application>
</manifest>
"#,
    );
    // - app_ok_aar: SCHEDULE_EXACT_ALARM in app, USE_EXACT_ALARM + POST_NOTIFICATIONS in AAR, good watchface meta-data
    write_file(
        &dir,
        "app_ok_aar/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" />
    <application android:label="OkAar">
        <meta-data
            android:name="com.google.android.wearable.watchface.wearableConfigurationAction"
            android:value="androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR" />
    </application>
</manifest>
"#,
    );
    // - app_ok_min28: depends on :lib_check (which calls canScheduleExactAlarms), minSdk=28
    write_file(
        &dir,
        "app_ok_min28/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.SCHEDULE_EXACT_ALARM" />
    <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
    <application android:label="Min28" />
</manifest>
"#,
    );
    // - app_no_dep: no credentials-play-services-auth and no androidx.wear.watchface:watchface
    write_file(
        &dir,
        "app_no_dep/src/main/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application android:label="NoDep">
        <meta-data
            android:name="com.google.android.wearable.watchface.wearableConfigurationAction"
            android:value="com.example.LEGACY" />
    </application>
</manifest>
"#,
    );

    let aar_perms = write_file(
        &dir,
        "aar-cache/perms/AndroidManifest.xml",
        r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-permission android:name="android.permission.USE_EXACT_ALARM" />
    <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
</manifest>
"#,
    );

    // Local stub for androidx.credentials.CreatePublicKeyCredentialRequest (declared once so it is unambiguous in World).
    write_file(
        &dir,
        "lib_check/src/main/java/androidx/credentials/Stub.kt",
        "package androidx.credentials\nclass CreatePublicKeyCredentialRequest(val requestJson: String)\n",
    );
    let code = r#"package test.pkg

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.os.Build
import androidx.credentials.CreatePublicKeyCredentialRequest

fun runAll(am: AlarmManager, pi: PendingIntent, nm: NotificationManager, n: Notification) {
    am.setExact(AlarmManager.RTC_WAKEUP, 10_000L, pi)
    nm.notify(1, n)
    CreatePublicKeyCredentialRequest("{}")
    if (Build.VERSION.SDK_INT >= 28) {
        CreatePublicKeyCredentialRequest("{}")
    }
}
"#;
    for m in ["app_bad", "app_ok_aar", "app_ok_min28", "app_no_dep"] {
        write_file(&dir, &format!("{m}/src/main/java/test/pkg/UseAll.kt"), code);
    }
    write_file(
        &dir,
        "lib_check/src/main/java/test/pkg/CheckExact.kt",
        "package test.pkg\nimport android.app.AlarmManager\nfun canSched(am: AlarmManager): Boolean = am.canScheduleExactAlarms()\n",
    );

    let model = Arc::new(Model {
        key: key::staleness_key(&dir),
        artifacts: vec![
            Artifact { coordinates: "androidx.credentials:credentials-play-services-auth:1.3.0".into(), path: dir.join("cred-auth.jar") },
            Artifact { coordinates: "androidx.wear.watchface:watchface:1.2.1".into(), path: dir.join("watchface.jar") },
        ],
        lib_manifests: vec![Artifact { coordinates: "com.lib:perms:1.0.0".into(), path: aar_perms }],
        modules: vec![
            Module {
                path: ":app_bad".into(),
                dir: "app_bad".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                target_sdk: Some(33),
                classpaths: vec![("debugCompileClasspath".into(), vec![0, 1])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_ok_aar".into(),
                dir: "app_ok_aar".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                target_sdk: Some(33),
                classpaths: vec![("debugCompileClasspath".into(), vec![1])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                ..Module::default()
            },
            Module {
                path: ":app_ok_min28".into(),
                dir: "app_ok_min28".into(),
                kind: Some("app".into()),
                min_sdk: Some(28),
                target_sdk: Some(33),
                project_deps: vec![":lib_check".into()],
                classpaths: vec![("debugCompileClasspath".into(), vec![0])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":app_no_dep".into(),
                dir: "app_no_dep".into(),
                kind: Some("app".into()),
                min_sdk: Some(24),
                target_sdk: Some(33),
                classpaths: vec![("debugCompileClasspath".into(), vec![])],
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
            Module {
                path: ":lib_check".into(),
                dir: "lib_check".into(),
                kind: Some("lib".into()),
                min_sdk: Some(24),
                manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                ..Module::default()
            },
        ],
        ..Model::default()
    });

    let run_checks = |only: &[&str], with_model: bool| {
        let mut cfg = Config::new(dir.clone());
        cfg.detekt_enabled = false;
        cfg.only = only.iter().map(|s| s.to_string()).collect();
        cfg.read_classpath_file(cp_path);
        if with_model {
            cfg.model = Some(Arc::clone(&model));
        }
        let run = Engine::new(cfg).run();
        run.findings
            .iter()
            .map(|f| (run.metas[f.rule as usize].id.to_string(), run.files[f.file as usize].rel.clone(), f.line))
            .collect::<Vec<_>>()
    };

    // 1. ScheduleExactAlarm: only app_bad reports (app_ok_aar has USE_EXACT_ALARM from AAR;
    //    app_ok_min28 depends on :lib_check which calls canScheduleExactAlarms; app_no_dep has no SCHEDULE_EXACT_ALARM).
    let exact = run_checks(&["ScheduleExactAlarm"], true);
    assert_eq!(exact, vec![("ScheduleExactAlarm".into(), "app_bad/src/main/java/test/pkg/UseAll.kt".into(), 11)]);
    assert!(run_checks(&["ScheduleExactAlarm"], false).is_empty());

    // 2. NotificationPermission: app_bad and app_no_dep lack POST_NOTIFICATIONS; app_ok_aar gets it from AAR; app_ok_min28 declares it.
    let notif = run_checks(&["NotificationPermission"], true);
    assert_eq!(
        notif,
        vec![
            ("NotificationPermission".into(), "app_bad/src/main/java/test/pkg/UseAll.kt".into(), 12),
            ("NotificationPermission".into(), "app_no_dep/src/main/java/test/pkg/UseAll.kt".into(), 12),
        ]
    );
    assert!(run_checks(&["NotificationPermission"], false).is_empty());

    // 3. PublicKeyCredential: only app_bad line 13 (minSdk 24 + play-services-auth, unguarded; line 15 is SDK_INT >= 28 guarded).
    let cred = run_checks(&["PublicKeyCredential"], true);
    assert_eq!(cred, vec![("PublicKeyCredential".into(), "app_bad/src/main/java/test/pkg/UseAll.kt".into(), 13)]);
    assert!(run_checks(&["PublicKeyCredential"], false).is_empty());

    // 4. WatchFaceForAndroidX: only app_bad line 6 (app_ok_aar has WATCH_FACE_EDITOR; app_no_dep lacks watchface dep).
    let wf = run_checks(&["WatchFaceForAndroidX"], true);
    assert_eq!(wf, vec![("WatchFaceForAndroidX".into(), "app_bad/src/main/AndroidManifest.xml".into(), 6)]);
    assert!(run_checks(&["WatchFaceForAndroidX"], false).is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wearable_configuration_action_uses_model_and_aar_manifests() {
    let dir = temp_dir("wearable_config_action");

    write_file(&dir, "settings.gradle.kts", "include(\":app_no_act\", \":app_no_cat\", \":app_no_cat_30\", \":app_no_meta\", \":app_dup\", \":app_aar_ok\", \":app_no_dep\")\n");
    for (m, min_sdk) in [
        ("app_no_act", 28),
        ("app_no_cat", 28),
        ("app_no_cat_30", 30),
        ("app_no_meta", 28),
        ("app_dup", 28),
        ("app_aar_ok", 28),
        ("app_no_dep", 28),
    ] {
        write_file(
            &dir,
            &format!("{m}/build.gradle.kts"),
            &format!("plugins {{ id(\"com.android.application\") }}\nandroid {{ defaultConfig {{ minSdk = {min_sdk}; targetSdk = 33 }} }}\n"),
        );
    }

    let meta_tag = r#"<meta-data android:name="com.google.android.wearable.watchface.wearableConfigurationAction" android:value="androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR"/>"#;
    let action_tag = r#"<action android:name="androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR"/>"#;
    let cat_tag = r#"<category android:name="com.google.android.wearable.watchface.category.WEARABLE_CONFIGURATION"/>"#;

    // 1. Metadata without activity -> WearableConfigurationAction ("Watch face configuration activity is missing")
    write_file(
        &dir,
        "app_no_act/src/main/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.noact\">\n\
             <application>\n\
               <service android:name=\".MyWatchFace\">\n\
                 {meta_tag}\n\
               </service>\n\
             </application>\n\
             </manifest>\n"
        ),
    );

    // 2. Metadata + activity without category at minSdk 28 -> WearableConfigurationAction ("Watch face configuration tag is required")
    let no_cat_manifest = format!(
        "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.nocat\">\n\
         <application>\n\
           <service android:name=\".MyWatchFace\">\n\
             {meta_tag}\n\
           </service>\n\
           <activity android:name=\".Editor\">\n\
             <intent-filter>\n\
               {action_tag}\n\
             </intent-filter>\n\
           </activity>\n\
         </application>\n\
         </manifest>\n"
    );
    write_file(&dir, "app_no_cat/src/main/AndroidManifest.xml", &no_cat_manifest);
    // 3. Same manifest at minSdk 30 -> OK
    write_file(&dir, "app_no_cat_30/src/main/AndroidManifest.xml", &no_cat_manifest);

    // 4. Activity without metadata at minSdk 28 -> WearableConfigurationAction ("`wearableConfigurationAction` metadata is missing")
    write_file(
        &dir,
        "app_no_meta/src/main/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.nometa\">\n\
             <application>\n\
               <activity android:name=\".Editor\">\n\
                 <intent-filter>\n\
                   {action_tag}\n\
                   {cat_tag}\n\
                 </intent-filter>\n\
               </activity>\n\
             </application>\n\
             </manifest>\n"
        ),
    );

    // 5. Duplicate configuration activities -> WearableActionDuplicate
    write_file(
        &dir,
        "app_dup/src/main/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.dup\">\n\
             <application>\n\
               <service android:name=\".MyWatchFace\">\n\
                 {meta_tag}\n\
               </service>\n\
               <activity android:name=\".Editor1\">\n\
                 <intent-filter>\n\
                   {action_tag}\n\
                   {cat_tag}\n\
                 </intent-filter>\n\
               </activity>\n\
               <activity android:name=\".Editor2\">\n\
                 <intent-filter>\n\
                   {action_tag}\n\
                   {cat_tag}\n\
                 </intent-filter>\n\
               </activity>\n\
             </application>\n\
             </manifest>\n"
        ),
    );

    // 6. Metadata in app, matching activity + category in AAR -> OK
    write_file(
        &dir,
        "app_aar_ok/src/main/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.aarok\">\n\
             <application>\n\
               <service android:name=\".MyWatchFace\">\n\
                 {meta_tag}\n\
               </service>\n\
             </application>\n\
             </manifest>\n"
        ),
    );
    let aar_editor = dir.join("aar-editor/AndroidManifest.xml");
    write_file(
        &dir,
        "aar-editor/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.lib.editor\">\n\
             <application>\n\
               <activity android:name=\".LibEditor\">\n\
                 <intent-filter>\n\
                   {action_tag}\n\
                   {cat_tag}\n\
                 </intent-filter>\n\
               </activity>\n\
             </application>\n\
             </manifest>\n"
        ),
    );

    // 7. Missing dependency on androidx.wear.watchface:watchface -> silent
    write_file(
        &dir,
        "app_no_dep/src/main/AndroidManifest.xml",
        &format!(
            "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.example.nodep\">\n\
             <application>\n\
               <service android:name=\".MyWatchFace\">\n\
                 {meta_tag}\n\
               </service>\n\
             </application>\n\
             </manifest>\n"
        ),
    );

    let make_mod = |name: &str, min_sdk: u32, cp: Vec<usize>, mans: Vec<usize>| Module {
        path: format!(":{name}"),
        dir: name.into(),
        kind: Some("app".into()),
        min_sdk: Some(min_sdk),
        target_sdk: Some(33),
        classpaths: vec![("debugCompileClasspath".into(), cp)],
        manifests: vec![("debugRuntimeClasspath".into(), mans)],
        ..Module::default()
    };

    let model = Arc::new(Model {
        key: key::staleness_key(&dir),
        artifacts: vec![Artifact {
            coordinates: "androidx.wear.watchface:watchface:1.2.1".into(),
            path: dir.join("watchface.jar"),
        }],
        lib_manifests: vec![Artifact {
            coordinates: "com.lib:editor:1.0.0".into(),
            path: aar_editor,
        }],
        modules: vec![
            make_mod("app_no_act", 28, vec![0], vec![]),
            make_mod("app_no_cat", 28, vec![0], vec![]),
            make_mod("app_no_cat_30", 30, vec![0], vec![]),
            make_mod("app_no_meta", 28, vec![0], vec![]),
            make_mod("app_dup", 28, vec![0], vec![]),
            make_mod("app_aar_ok", 28, vec![0], vec![0]),
            make_mod("app_no_dep", 28, vec![], vec![]),
        ],
        ..Model::default()
    });

    let run = |with_model: bool| {
        let mut cfg = Config::new(dir.clone());
        cfg.detekt_enabled = false;
        cfg.only = vec!["WearableConfigurationAction".into(), "WearableActionDuplicate".into()];
        if with_model {
            cfg.model = Some(Arc::clone(&model));
        }
        let r = Engine::new(cfg).run();
        r.findings
            .iter()
            .map(|f| (r.metas[f.rule as usize].id.to_string(), r.files[f.file as usize].rel.clone(), f.line, f.msg.clone()))
            .collect::<Vec<_>>()
    };

    let got = run(true);
    assert_eq!(
        got,
        vec![
            (
                "WearableActionDuplicate".into(),
                "app_dup/src/main/AndroidManifest.xml".into(),
                14,
                "Duplicate watch face configuration activities found".into(),
            ),
            (
                "WearableConfigurationAction".into(),
                "app_no_act/src/main/AndroidManifest.xml".into(),
                4,
                "Watch face configuration activity is missing".into(),
            ),
            (
                "WearableConfigurationAction".into(),
                "app_no_cat/src/main/AndroidManifest.xml".into(),
                8,
                "Watch face configuration tag is required".into(),
            ),
            (
                "WearableConfigurationAction".into(),
                "app_no_meta/src/main/AndroidManifest.xml".into(),
                5,
                "`wearableConfigurationAction` metadata is missing".into(),
            ),
        ]
    );
    assert!(run(false).is_empty(), "without .dittomark/model, WearableConfigurationAction/WearableActionDuplicate must stay silent");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invalid_fragment_version_for_activity_result_model_and_gradle() {
    let dir = temp_dir("act-result-frag-ver");
    write_file(
        &dir,
        "settings.gradle.kts",
        "include(\":app_old\", \":app_old_rc\", \":app_ok_130\", \":app_ok_alpha\", \":app_ok_191\", \":app_ok_1100\", \":app_ktx_only\", \":app_no_frag\", \":lib_old\", \":lib_api_dsl\")\n",
    );
    for m in [
        "app_old",
        "app_old_rc",
        "app_ok_130",
        "app_ok_alpha",
        "app_ok_191",
        "app_ok_1100",
        "app_ktx_only",
        "app_no_frag",
    ] {
        write_file(&dir, &format!("{m}/build.gradle.kts"), "plugins { id(\"com.android.application\") }\n");
    }
    write_file(&dir, "lib_old/build.gradle.kts", "plugins { id(\"com.android.library\") }\n");
    write_file(
        &dir,
        "lib_api_dsl/build.gradle.kts",
        "plugins { id(\"com.android.library\") }\ndependencies {\n    api(\"androidx.fragment:fragment:1.2.5\")\n}\n",
    );

    let sample_kt = r#"package test.pkg

import android.annotation.SuppressLint

class Caller {
    fun registerForActivityResult(x: Int) {}

    fun bad() {
        registerForActivityResult(1)
        this.registerForActivityResult(2)
        val registerForActivityResult: (Int) -> Unit = {}
        registerForActivityResult(3)
    }

    @Suppress("InvalidFragmentVersionForActivityResult")
    fun suppressedKotlin() {
        registerForActivityResult(4)
    }

    @SuppressLint("InvalidFragmentVersionForActivityResult")
    fun suppressedLint() {
        registerForActivityResult(5)
    }
}
"#;
    for m in [
        "app_old",
        "app_old_rc",
        "app_ok_130",
        "app_ok_alpha",
        "app_ok_191",
        "app_ok_1100",
        "app_ktx_only",
        "app_no_frag",
        "lib_old",
        "lib_api_dsl",
    ] {
        write_file(&dir, &format!("{m}/src/main/java/test/pkg/Caller.kt"), sample_kt);
    }
    // Test source in :app_old must NOT be reported (Scope.JAVA_FILE + Scope.GRADLE_FILE, no TEST_SOURCES).
    write_file(
        &dir,
        "app_old/src/test/java/test/pkg/CallerTest.kt",
        "package test.pkg\nclass CallerTest { fun registerForActivityResult() {} fun t() { registerForActivityResult() } }\n",
    );

    let model = Arc::new(Model {
        key: key::staleness_key(&dir),
        artifacts: vec![
            Artifact { coordinates: "androidx.fragment:fragment:1.2.5".into(), path: dir.join("frag-1.2.5.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.2.5-rc01".into(), path: dir.join("frag-1.2.5-rc01.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.3.0".into(), path: dir.join("frag-1.3.0.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.3.0-alpha01".into(), path: dir.join("frag-1.3.0-alpha01.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.9.1".into(), path: dir.join("frag-1.9.1.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.10.0".into(), path: dir.join("frag-1.10.0.aar") },
            Artifact { coordinates: "androidx.fragment:fragment-ktx:1.2.5".into(), path: dir.join("frag-ktx-1.2.5.aar") },
            Artifact { coordinates: "androidx.fragment:fragment:1.2.0".into(), path: dir.join("frag-1.2.0.aar") },
        ],
        modules: vec![
            Module { path: ":app_old".into(), dir: "app_old".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![0])], ..Module::default() },
            Module { path: ":app_old_rc".into(), dir: "app_old_rc".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![1])], ..Module::default() },
            Module { path: ":app_ok_130".into(), dir: "app_ok_130".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![2])], ..Module::default() },
            Module { path: ":app_ok_alpha".into(), dir: "app_ok_alpha".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![3])], ..Module::default() },
            Module { path: ":app_ok_191".into(), dir: "app_ok_191".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![4])], ..Module::default() },
            Module { path: ":app_ok_1100".into(), dir: "app_ok_1100".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![5])], ..Module::default() },
            Module { path: ":app_ktx_only".into(), dir: "app_ktx_only".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![6])], ..Module::default() },
            Module { path: ":app_no_frag".into(), dir: "app_no_frag".into(), kind: Some("app".into()), classpaths: vec![("debugCompileClasspath".into(), vec![])], ..Module::default() },
            Module { path: ":lib_old".into(), dir: "lib_old".into(), kind: Some("lib".into()), classpaths: vec![("debugCompileClasspath".into(), vec![7])], ..Module::default() },
            Module { path: ":lib_api_dsl".into(), dir: "lib_api_dsl".into(), kind: Some("lib".into()), classpaths: vec![("debugCompileClasspath".into(), vec![0])], ..Module::default() },
        ],
        ..Model::default()
    });

    let run = |with_model: bool| {
        let mut cfg = Config::new(dir.clone());
        cfg.detekt_enabled = false;
        cfg.only = vec!["InvalidFragmentVersionForActivityResult".into()];
        if with_model {
            cfg.model = Some(Arc::clone(&model));
        }
        let r = Engine::new(cfg).run();
        r.findings
            .iter()
            .map(|f| (r.files[f.file as usize].rel.clone(), f.line, f.col, f.msg.clone()))
            .collect::<Vec<_>>()
    };

    let msg = "Upgrade Fragment version to at least 1.3.0.".to_string();
    let got = run(true);
    assert_eq!(
        got,
        vec![
            ("app_old/src/main/java/test/pkg/Caller.kt".into(), 9, 9, msg.clone()),
            ("app_old/src/main/java/test/pkg/Caller.kt".into(), 10, 9, msg.clone()),
            ("app_old_rc/src/main/java/test/pkg/Caller.kt".into(), 9, 9, msg.clone()),
            ("app_old_rc/src/main/java/test/pkg/Caller.kt".into(), 10, 9, msg.clone()),
            ("lib_api_dsl/src/main/java/test/pkg/Caller.kt".into(), 9, 9, msg.clone()),
            ("lib_api_dsl/src/main/java/test/pkg/Caller.kt".into(), 10, 9, msg.clone()),
            ("lib_old/src/main/java/test/pkg/Caller.kt".into(), 9, 9, msg.clone()),
            ("lib_old/src/main/java/test/pkg/Caller.kt".into(), 10, 9, msg.clone()),
        ]
    );

    // Without .dittomark/model, only the explicit `api("androidx.fragment:fragment:1.2.5")` DSL module reports.
    let no_model = run(false);
    assert_eq!(
        no_model,
        vec![
            ("lib_api_dsl/src/main/java/test/pkg/Caller.kt".into(), 9, 9, msg.clone()),
            ("lib_api_dsl/src/main/java/test/pkg/Caller.kt".into(), 10, 9, msg.clone()),
        ]
    );

    let _ = std::fs::remove_dir_all(&dir);
}
