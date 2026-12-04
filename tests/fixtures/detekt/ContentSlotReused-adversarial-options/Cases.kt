package adv

@Composable fun S1(content: Slot) { content(); content() }
@Composable fun S2(content: Slot?) { content?.invoke(); content?.invoke() }
@Composable fun S3(content: @Composable Fn) { content(); content() }
@Composable fun S4(content: Fn) { content(); content() }
@Composable fun S5(content: @Composable Fn?) { content?.invoke(); content?.invoke() }
