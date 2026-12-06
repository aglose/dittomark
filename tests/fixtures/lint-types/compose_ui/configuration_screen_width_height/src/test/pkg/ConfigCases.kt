package test.pkg

import android.annotation.SuppressLint
import android.content.res.Configuration
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalConfiguration

fun getConfig(): Configuration = Configuration()

class FakeConfig {
    val screenWidthDp: Int = 100
    val screenHeightDp: Int = 200
}

@Composable
fun BadInComposable(cfg: Configuration, nullable: Configuration?) {
    val w1 = LocalConfiguration.current.screenWidthDp
    val h1 = LocalConfiguration.current.screenHeightDp
    val w2 = cfg.screenWidthDp
    val h2 = cfg.screenHeightDp
    val w3 = getConfig().screenWidthDp
    val w4 = nullable?.screenWidthDp
    val w5 = (cfg).screenHeightDp

    listOf(1).forEach {
        val w6 = cfg.screenWidthDp
    }
}

@Composable
fun BadInNonComposableLambda() {
    val config = LocalConfiguration.current
    val fqConfig = androidx.compose.ui.platform.LocalConfiguration.current
    val cb = {
        val w = config.screenWidthDp
        val h = fqConfig.screenHeightDp
    }
    cb()
}

fun GoodOutsideComposable(cfg: Configuration) {
    val w = cfg.screenWidthDp
    val h = cfg.screenHeightDp
}

@Composable
fun GoodOtherCases(cfg: Configuration, fake: FakeConfig) {
    val o = cfg.orientation
    val d = cfg.densityDpi
    val fw = fake.screenWidthDp
    val fh = fake.screenHeightDp

    with(cfg) {
        val unqualified = screenWidthDp
    }

    val cb = {
        val w = cfg.screenWidthDp
    }
    cb()

    @Suppress("ConfigurationScreenWidthHeight")
    val s1 = LocalConfiguration.current.screenWidthDp

    @SuppressLint("ConfigurationScreenWidthHeight")
    val s2 = LocalConfiguration.current.screenHeightDp
}
