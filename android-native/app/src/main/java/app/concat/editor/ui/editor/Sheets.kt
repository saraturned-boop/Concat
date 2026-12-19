// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.editor

import android.Manifest
import app.concat.editor.R
import androidx.compose.ui.res.stringResource
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.concat.editor.export.EXPORT_RATES
import app.concat.editor.export.EXPORT_SIDES
import app.concat.editor.export.ExportChoice
import app.concat.editor.export.ExportKind
import app.concat.editor.export.ExportManager
import app.concat.editor.export.ExportQuality
import app.concat.editor.export.ExportState
import app.concat.editor.models.sizeLabel
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import app.concat.editor.ui.Palette

/** Settings, then the waiting panel, then the finished video with Share and Save to files. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ExportSheet(model: EditorViewModel, onDismiss: () -> Unit) {
    val context = LocalContext.current
    val state by model.exports.state.collectAsStateWithLifecycle()
    val editor by model.ui.collectAsStateWithLifecycle()
    var choice by remember { mutableStateOf(model.exports.lastChoice) }
    // The progress notification needs the permission from API 33; the
    // export runs either way.
    val askNotifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        model.export(choice)
    }
    fun start() {
        val needs = Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        if (needs) askNotifications.launch(Manifest.permission.POST_NOTIFICATIONS) else model.export(choice)
    }
    val close = {
        model.exports.dismiss()
        onDismiss()
    }

    ModalBottomSheet(onDismissRequest = { if (state !is ExportState.Running) close() else onDismiss() }) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            when (val now = state) {
                ExportState.Idle -> {
                    Text(stringResource(R.string.common_export), fontWeight = FontWeight.SemiBold, fontSize = 16.sp)
                    val view = editor.view
                    ExportLabel(stringResource(R.string.export_resolution))
                    ExportChips(EXPORT_SIDES.map { it.first }, choice.shortSide, { side -> EXPORT_SIDES.first { it.first == side }.second }) {
                        choice = choice.copy(shortSide = it)
                    }
                    ExportLabel(stringResource(R.string.common_frameRate))
                    val asTimeline = stringResource(R.string.export_asTheTimeline)
                    ExportChips(listOf<Int?>(null) + EXPORT_RATES, choice.fps, { it?.toString() ?: asTimeline }) {
                        choice = choice.copy(fps = it)
                    }
                    ExportLabel(stringResource(R.string.phoneExport_quality))
                    ExportChips(ExportQuality.entries, choice.quality, { stringResource(it.label) }) {
                        choice = choice.copy(quality = it)
                    }
                    if (view != null && view.duration > 0) {
                        val bytes = choice.estimate(view.width, view.height, view.fps, view.duration)
                        Text(stringResource(R.string.phoneExport_estimate, sizeLabel(bytes)), color = Palette.muted, fontSize = 12.sp)
                    }
                    Button(onClick = ::start, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.common_export)) }
                }
                is ExportState.Running -> ExportRunningBody(now, model.exports::cancel)
                is ExportState.Done -> ExportDoneBody(now, model.exports, close)
                is ExportState.Failed -> ExportFailedBody(now, model.exports::dismiss)
            }
            Spacer(Modifier.height(8.dp).navigationBarsPadding())
        }
    }
}

/**
 * The app's one generation as a sheet of its own, wherever the person is
 * when it runs or ends: what the editor's Export sheet shows for a
 * running, finished or failed generation - and none of the export
 * settings, which belong to an open project. The launch screen opens it
 * when a generation ends, and from the line that carries one at work.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ExportStatusSheet(exports: ExportManager, onDismiss: () -> Unit) {
    val state by exports.state.collectAsStateWithLifecycle()
    LaunchedEffect(state) { if (state is ExportState.Idle) onDismiss() }
    ModalBottomSheet(onDismissRequest = { if (state !is ExportState.Running) { exports.dismiss(); onDismiss() } else onDismiss() }) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            when (val now = state) {
                ExportState.Idle -> {}
                is ExportState.Running -> ExportRunningBody(now, exports::cancel)
                is ExportState.Done -> ExportDoneBody(now, exports, { exports.dismiss(); onDismiss() })
                is ExportState.Failed -> ExportFailedBody(now, { exports.dismiss(); onDismiss() })
            }
            Spacer(Modifier.height(8.dp).navigationBarsPadding())
        }
    }
}

/**
 * The waiting panel: what is being made, how far it has got, the words
 * that say the person may leave, and the one way it can be stopped. The
 * percent counts up with the engine's own steps between the two the bar
 * has, so it moves as one smooth line and not a stair of jumps.
 */
@Composable
fun ExportRunningBody(running: ExportState.Running, onCancel: () -> Unit) {
    val context = LocalContext.current
    val shown by animateFloatAsState(
        targetValue = running.fraction,
        animationSpec = tween(durationMillis = 250, easing = LinearEasing),
        label = "render-progress",
    )
    Text(
        stringResource(
            if (running.kind == ExportKind.Channel) R.string.phoneSheets_making else R.string.phoneSheets_exporting,
            running.title,
        ),
        fontWeight = FontWeight.SemiBold,
        fontSize = 16.sp,
    )
    Text("${(shown * 100).toInt()}%", color = Palette.accent, fontSize = 32.sp, fontWeight = FontWeight.Bold)
    if (running.fraction <= 0f) {
        LinearProgressIndicator(Modifier.fillMaxWidth().height(6.dp))
    } else {
        LinearProgressIndicator(progress = { shown }, modifier = Modifier.fillMaxWidth().height(6.dp))
    }
    Text(running.stageLine(context), color = Palette.muted, fontSize = 12.sp)
    Text(stringResource(R.string.phoneSheets_carriesOn), color = Palette.muted, fontSize = 12.sp)
    OutlinedButton(onClick = onCancel, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.common_cancel)) }
}

/**
 * The finished video presented to the person: its file, where it was put,
 * and its two ways out - Share, to any app the phone has, and Save to
 * files, to a place of their own picked in the system picker. What was
 * published to Movies is already theirs; Done puts the sheet away.
 */
@Composable
fun ExportDoneBody(done: ExportState.Done, exports: ExportManager, onClose: () -> Unit) {
    val context = LocalContext.current
    var saved by remember { mutableStateOf(false) }
    val saveFile = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("video/mp4")) { uri ->
        if (uri != null) {
            exports.saveTo(done, uri)
            saved = true
        }
    }
    Text(stringResource(R.string.phoneSheets_exported), fontWeight = FontWeight.SemiBold, fontSize = 16.sp)
    Text(done.file.name, fontSize = 13.sp)
    Text(done.note ?: stringResource(R.string.phoneExport_savedToMovies), color = Palette.muted, fontSize = 12.sp)
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Button(onClick = { context.startActivity(exports.shareIntent(done)) }, modifier = Modifier.weight(1f)) {
            Text(stringResource(R.string.phoneSheets_share))
        }
        OutlinedButton(onClick = { saveFile.launch(done.file.name) }, modifier = Modifier.weight(1f)) {
            Text(stringResource(R.string.phoneExport_saveToFiles))
        }
    }
    if (saved) Text(stringResource(R.string.phoneExport_savedToFile), color = Palette.accent, fontSize = 12.sp)
    OutlinedButton(onClick = onClose, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.phoneCommon_done)) }
}

/** How a generation that did not get through is said: what it was, what went wrong, and the way back. */
@Composable
fun ExportFailedBody(failed: ExportState.Failed, onBack: () -> Unit) {
    Text(
        stringResource(if (failed.cancelled) R.string.phoneSheets_cancelled else R.string.phoneSheets_failed),
        fontWeight = FontWeight.SemiBold,
        fontSize = 16.sp,
    )
    if (!failed.cancelled) Text(failed.message, color = Palette.muted, fontSize = 12.sp)
    Button(onClick = onBack, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.phoneCommon_back)) }
}

@Composable
private fun ExportLabel(text: String) = Text(text, color = Palette.muted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)

/** One row of choices, scrolling sideways on a narrow phone. */
@Composable
private fun <T> ExportChips(options: List<T>, chosen: T, label: @Composable (T) -> String, onChoose: (T) -> Unit) {
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        for (option in options) {
            FilterChip(selected = option == chosen, onClick = { onChoose(option) }, label = { Text(label(option)) })
        }
    }
}
