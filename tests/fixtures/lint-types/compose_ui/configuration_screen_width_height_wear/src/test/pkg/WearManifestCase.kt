package test.pkg

import android.content.res.Configuration
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalConfiguration

@Composable
fun WearManifestSkipped(cfg: Configuration) {
    val w1 = LocalConfiguration.current.screenWidthDp
    val h1 = LocalConfiguration.current.screenHeightDp
    val w2 = cfg.screenWidthDp
}
