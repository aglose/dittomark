package test.pkg

import androidx.window.RequiresWindowSdkExtension
import androidx.window.WindowSdkExtensions

class WindowApi {
    @RequiresWindowSdkExtension(version = 2)
    fun needV2() {}

    @RequiresWindowSdkExtension(version = 5)
    fun needV5() {}
}

fun badUnchecked(api: WindowApi) {
    api.needV2()
    api.needV5()
}

fun okChecked(api: WindowApi) {
    if (WindowSdkExtensions.getInstance().extensionVersion >= 2) {
        api.needV2()
    }
    if (WindowSdkExtensions.getInstance().extensionVersion >= 5) {
        api.needV5()
    }
}

fun badTooLow(api: WindowApi) {
    if (WindowSdkExtensions.getInstance().extensionVersion >= 2) {
        api.needV5()
    }
}

@RequiresWindowSdkExtension(version = 5)
fun okAnnotated(api: WindowApi) {
    api.needV2()
    api.needV5()
}

@RequiresWindowSdkExtension(version = 2)
fun badAnnotatedTooLow(api: WindowApi) {
    api.needV5()
}
