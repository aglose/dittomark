package test.pkg

import com.skydoves.compose.stability.runtime.TraceRecomposition as TR
import androidx.compose.runtime.Composable as C

@TR
fun AliasedTrace() {}

@TR
@C
fun AliasedBoth() {}
