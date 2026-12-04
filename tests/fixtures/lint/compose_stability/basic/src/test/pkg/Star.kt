package test.pkg

import com.skydoves.compose.stability.runtime.*

@TraceRecomposition
fun StarImported() {}

@TraceRecomposition
@Composable
fun UnresolvedComposable() {}
