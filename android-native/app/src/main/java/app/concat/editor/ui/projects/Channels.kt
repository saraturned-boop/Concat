// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.projects

import android.app.Application
import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewModelScope
import app.concat.editor.R
import app.concat.editor.api.ApiEvent
import app.concat.editor.api.ChannelCard
import app.concat.editor.api.SourceInfo
import app.concat.editor.concat
import app.concat.editor.export.ExportKind
import app.concat.editor.export.ExportState
import app.concat.editor.ui.components.ChoiceChip
import app.concat.editor.ui.components.ConcatIcon
import app.concat.editor.ui.icons.ConcatIcons
import app.concat.editor.ui.theme.ConcatColors
import app.concat.editor.ui.theme.ConcatType
import app.concat.editor.ui.theme.Radii
import app.concat.editor.ui.theme.Spacing
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/**
 * The person's channels as the launch screen carries them: the cards and
 * their Generate, the one press at a time, and the first-run choice the
 * app opens on. One channel for each thing they make - its own pool of
 * clips, its own recipe, its own list of what it has made - entered from
 * here at any time.
 *
 * The one press is the API's `channel.generate`: a clip of the pool
 * picked at random from the ones not yet made, fetched, made into a
 * project, written as a video. The press runs in the app's one generation
 * manager, beside the editor's export: it starts there, it is held in the
 * foreground there, and its finished video is presented there, to be
 * saved and shared, wherever the person is when it ends. The card reads
 * the press's progress from the manager, so it carries on saying where it
 * has got however the person moves about; this model keeps the counts the
 * events change.
 */
class ChannelsViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application.concat
    private val _ui = MutableStateFlow(ChannelsUi())
    val ui: StateFlow<ChannelsUi> = _ui

    init {
        // A press ends: the counts of made videos have moved, whatever
        // surface was watching. How it ended is presented by the manager.
        viewModelScope.launch {
            app.api.events.collect { event ->
                when (event) {
                    is ApiEvent.ChannelDone, is ApiEvent.ChannelFailed -> reload()
                    else -> {}
                }
            }
        }
        // The press as the manager holds it, for the card: which channel,
        // and where its video has got. Reading it there keeps the card
        // saying it however the screens come and go around the press.
        viewModelScope.launch {
            app.exports.state.collect { state ->
                val running = state as? ExportState.Running
                _ui.update {
                    it.copy(
                        generating = if (running is ExportState.Running && running.kind == ExportKind.Channel) running.channelId else null,
                        stage = running?.stage,
                        fraction = running?.fraction?.toDouble() ?: 0.0,
                    )
                }
            }
        }
    }

    /** Reads the channels with their counts, and the first-run question when no choice was ever made. */
    fun reload() {
        viewModelScope.launch {
            try {
                val channels = app.api.channelList()
                _ui.update { it.copy(channels = channels, loading = false, onboarding = firstRun() && channels.isEmpty()) }
            } catch (error: Exception) {
                _ui.update { it.copy(loading = false, message = error.message) }
            }
        }
    }

    /**
     * One press on a channel's Generate: the generation manager starts and
     * holds it, and the finished video is presented from there. Another
     * generation already running is said, with nothing begun.
     */
    fun generate(channel: ChannelCard) {
        if (!app.exports.startChannel(channel.id, channel.name)) {
            _ui.update { it.copy(message = getApplication<Application>().getString(R.string.phoneExport_alreadyRunning)) }
        }
    }

    /** The stop of the press that is running: the person asked, and nothing is said when it stops. */
    fun cancel() {
        app.exports.cancel()
    }

    /** Makes a channel of `kind`, named `name` - the first-run choice's own channel arrives this way too. */
    fun makeChannel(kind: String, name: String) {
        viewModelScope.launch {
            try {
                app.api.channelMake(kind, name)
                _ui.update { it.copy(message = getApplication<Application>().getString(R.string.channels_made, name)) }
                reload()
            } catch (error: Exception) {
                _ui.update { it.copy(message = error.message) }
            }
        }
    }

    /** Takes a channel out; its made videos stay, as any project does. */
    fun removeChannel(channel: ChannelCard) {
        viewModelScope.launch {
            try {
                app.api.channelRemove(channel.id)
                _ui.update { it.copy(message = getApplication<Application>().getString(R.string.channels_removed, channel.name)) }
                reload()
            } catch (error: Exception) {
                _ui.update { it.copy(message = error.message) }
            }
        }
    }

    /** The clips of a channel's pool, with which have been made already. */
    fun sources(channel: ChannelCard, onRead: (List<SourceInfo>) -> Unit, onError: (String) -> Unit) {
        viewModelScope.launch {
            try {
                onRead(app.api.channelSources(channel.id))
            } catch (error: Exception) {
                onError(error.message ?: "")
            }
        }
    }

    /** A clip's name and link, joined to the pool. */
    fun addSource(channel: ChannelCard, name: String, url: String, onDone: (List<SourceInfo>) -> Unit, onError: (String) -> Unit) {
        viewModelScope.launch {
            try {
                app.api.channelSourceAdd(channel.id, name, url)
                onDone(app.api.channelSources(channel.id))
                reload()
            } catch (error: Exception) {
                onError(error.message ?: "")
            }
        }
    }

    /** Takes a clip out of the pool; the past stays as it was. */
    fun removeSource(channel: ChannelCard, source: SourceInfo, onDone: (List<SourceInfo>) -> Unit) {
        viewModelScope.launch {
            try {
                app.api.channelSourceRemove(channel.id, source.id)
                onDone(app.api.channelSources(channel.id))
                reload()
            } catch (error: Exception) {
                _ui.update { it.copy(message = error.message) }
            }
        }
    }

    /** The first-run choice has been made: remembered where the phone keeps its own state. */
    fun chosen() {
        getApplication<Application>()
            .getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().putBoolean(CHOSEN, true).apply()
        _ui.update { it.copy(onboarding = false) }
    }

    /** Whether no choice was ever made on this phone. */
    private fun firstRun(): Boolean =
        !getApplication<Application>().getSharedPreferences(PREFS, Context.MODE_PRIVATE).getBoolean(CHOSEN, false)

    fun dismissMessage() = _ui.update { it.copy(message = null) }

    private companion object {
        const val PREFS = "concat"
        const val CHOSEN = "content_chosen"
    }
}

/** The channels as the launch screen holds them. */
data class ChannelsUi(
    val channels: List<ChannelCard> = emptyList(),
    val loading: Boolean = true,
    val message: String? = null,
    /** The channel whose Generate is running, by id. */
    val generating: String? = null,
    /** Where the running press has got: "fetch", "make" or "export". */
    val stage: String? = null,
    /** How far through that stage, 0..1. */
    val fraction: Double = 0.0,
    /** The first-run choice is asked: the overlay is up. */
    val onboarding: Boolean = false,
)

/** The channel marks the cards draw, in the order the kinds are named. */
private val MARKS = listOf(ConcatIcons.Sparkle, ConcatIcons.Rows, ConcatIcons.Film)

/**
 * The channels row: a card each - its mark, its name, its one line of
 * life, and its Generate, which says where it has got instead of the
 * verb while it runs - and the add-a-channel tile at the end. A tap on a
 * card opens the channel's own sheet; the tile opens the add-a-channel
 * sheet.
 */
@Composable
fun ChannelsRow(model: ChannelsViewModel, onOpenChannel: (ChannelCard) -> Unit, onAddChannel: () -> Unit) {
    val ui by model.ui.collectAsStateWithLifecycle()
    Column(verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
        Text(stringResource(R.string.channels_yours), style = ConcatType.title, color = ConcatColors.fg)
        for (channel in ui.channels) {
            ChannelTile(
                channel = channel,
                running = ui.generating == channel.id,
                stage = ui.stage,
                fraction = ui.fraction,
                onGenerate = { model.generate(channel) },
                onStop = model::cancel,
                onOpen = { onOpenChannel(channel) },
            )
        }
        AddChannelTile(onClick = onAddChannel)
    }
}

/** One channel's card: everything the person does with a channel starts here. */
@Composable
private fun ChannelTile(
    channel: ChannelCard,
    running: Boolean,
    stage: String?,
    fraction: Double,
    onGenerate: () -> Unit,
    onStop: () -> Unit,
    onOpen: () -> Unit,
) {
    Column(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(Radii.lg)).background(ConcatColors.launchPanel)
            .clickable(onClickLabel = channel.name, onClick = onOpen),
    ) {
        Row(Modifier.padding(horizontal = Spacing.md, vertical = Spacing.sm), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(44.dp).clip(CircleShape).background(ConcatColors.raised), contentAlignment = Alignment.Center) {
                ConcatIcon(MARKS[channel.kindIndex.coerceIn(0, 2)], tint = ConcatColors.accent, size = 22.dp)
            }
            Spacer(Modifier.width(Spacing.md))
            Column(Modifier.weight(1f)) {
                Text(channel.name, style = ConcatType.label.copy(fontSize = ConcatType.body.fontSize), color = ConcatColors.fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(countLine(channel.clips, channel.made), style = ConcatType.caption, color = ConcatColors.fgDim)
            }
            if (running) {
                TextButton(onClick = onStop) { Text(stringResource(R.string.channels_stop), color = ConcatColors.fgMuted) }
            } else {
                TextButton(onClick = onGenerate) { Text(stringResource(R.string.channels_generate), color = ConcatColors.accent) }
            }
        }
        if (running) {
            Column(Modifier.padding(start = Spacing.md, end = Spacing.md, bottom = Spacing.md)) {
                Text(
                    when (stage) {
                        "fetch" -> stringResource(R.string.channels_fetching)
                        "make" -> stringResource(R.string.channels_making)
                        "export" -> stringResource(R.string.channels_writing)
                        else -> stringResource(R.string.channels_generate)
                    },
                    style = ConcatType.caption,
                    color = ConcatColors.fgMuted,
                )
                Spacer(Modifier.height(4.dp))
                LinearProgressIndicator(progress = { fraction.toFloat().coerceIn(0f, 1f) }, modifier = Modifier.fillMaxWidth().height(4.dp))
            }
        }
    }
}

/** The channel's one line of life, in the language chosen. */
@Composable
private fun countLine(clips: Int, made: Int): String =
    if (clips == 0) stringResource(R.string.channels_noClipsYet) else stringResource(R.string.channels_countLine, clips, made)

/** The add-a-channel tile. */
@Composable
private fun AddChannelTile(onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(Radii.lg)).background(ConcatColors.launchPanel)
            .border(1.dp, ConcatColors.line, RoundedCornerShape(Radii.lg))
            .clickable(onClickLabel = stringResource(R.string.channels_add), onClick = onClick)
            .padding(horizontal = Spacing.md, vertical = Spacing.sm),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(44.dp).clip(CircleShape).background(ConcatColors.raised), contentAlignment = Alignment.Center) {
            ConcatIcon(ConcatIcons.Plus, tint = ConcatColors.accent, size = 20.dp)
        }
        Spacer(Modifier.width(Spacing.md))
        Text(stringResource(R.string.channels_add), style = ConcatType.label.copy(fontSize = ConcatType.body.fontSize), color = ConcatColors.fgMuted)
    }
}

/**
 * The channel's own sheet: the clips of its pool with which have been
 * made already, the form that joins another, and its own verbs - Tune,
 * which opens the Production page on this channel's recipe, and Remove,
 * which asks first.
 */
@Composable
fun ChannelSheet(
    model: ChannelsViewModel,
    channel: ChannelCard,
    onDismiss: () -> Unit,
    onTune: (ChannelCard) -> Unit,
) {
    var pool by remember { mutableStateOf<List<SourceInfo>>(emptyList()) }
    var error by remember { mutableStateOf("") }
    var removing by remember { mutableStateOf(false) }
    LaunchedEffect(channel.id) {
        model.sources(channel, onRead = { pool = it }, onError = { error = it })
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = ConcatColors.launchRaised,
        title = { Text(channel.name, style = ConcatType.title) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                Text(countLine(channel.clips, channel.made), style = ConcatType.caption, color = ConcatColors.fgDim)
                if (error.isNotEmpty()) Text(error, style = ConcatType.caption, color = ConcatColors.danger)
                SourceForm(model, channel, onAdded = { pool = it }, onError = { error = it })
                for (source in pool) {
                    SourceRow(source, onRemove = { model.removeSource(channel, source) { pool = it } })
                }
            }
        },
        confirmButton = {
            TextButton(onClick = { onTune(channel) }) { Text(stringResource(R.string.channels_tune), color = ConcatColors.accent) }
        },
        dismissButton = {
            TextButton(onClick = { removing = true }) { Text(stringResource(R.string.channels_remove), color = ConcatColors.danger) }
        },
    )
    if (removing) {
        AlertDialog(
            onDismissRequest = { removing = false },
            containerColor = ConcatColors.launchRaised,
            title = { Text(stringResource(R.string.channels_removeTitle), style = ConcatType.title) },
            text = { Text(stringResource(R.string.channels_removeMessage, channel.name), style = ConcatType.body, color = ConcatColors.fgMuted) },
            confirmButton = {
                TextButton(onClick = {
                    removing = false
                    onDismiss()
                    model.removeChannel(channel)
                }) { Text(stringResource(R.string.channels_remove), color = ConcatColors.danger) }
            },
            dismissButton = { TextButton(onClick = { removing = false }) { Text(stringResource(R.string.common_cancel)) } },
        )
    }
}

/** The form that joins a clip to the pool: a name and a direct download link. */
@Composable
private fun SourceForm(model: ChannelsViewModel, channel: ChannelCard, onAdded: (List<SourceInfo>) -> Unit, onError: (String) -> Unit) {
    var name by remember { mutableStateOf("") }
    var url by remember { mutableStateOf("") }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
        OutlinedTextField(
            value = url,
            onValueChange = { url = it },
            singleLine = true,
            label = { Text(stringResource(R.string.channels_clipLink)) },
            modifier = Modifier.weight(1f),
        )
        TextButton(
            onClick = {
                model.addSource(channel, name, url, onAdded = onAdded, onError = onError)
                url = ""
                name = ""
            },
            enabled = url.isNotBlank(),
        ) { Text(stringResource(R.string.channels_addClip), color = ConcatColors.accent) }
    }
    OutlinedTextField(
        value = name,
        onValueChange = { name = it },
        singleLine = true,
        label = { Text(stringResource(R.string.channels_clipName)) },
        modifier = Modifier.fillMaxWidth(),
    )
}

/** One clip of the pool, as the sheet lists it: its name, its link elided, its made mark, its way out. */
@Composable
private fun SourceRow(source: SourceInfo, onRemove: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        ConcatIcon(
            if (source.made) ConcatIcons.Check else ConcatIcons.Film,
            tint = if (source.made) ConcatColors.accent else ConcatColors.fgDim,
            size = 16.dp,
        )
        Spacer(Modifier.width(Spacing.sm))
        Column(Modifier.weight(1f)) {
            Text(source.name, style = ConcatType.label, color = if (source.made) ConcatColors.fgDim else ConcatColors.fg, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(source.url, style = ConcatType.caption, color = ConcatColors.fgDim, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        TextButton(onClick = onRemove, enabled = !source.made) { Text(stringResource(R.string.common_remove), color = ConcatColors.fgMuted) }
    }
}

/** The add-a-channel sheet: which kind, and what it is called. */
@Composable
fun AddChannelSheet(model: ChannelsViewModel, onDismiss: () -> Unit) {
    var kind by remember { mutableStateOf(0) }
    var name by remember { mutableStateOf(stringResource(R.string.onboarding_greenScreen)) }
    var error by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = ConcatColors.launchRaised,
        title = { Text(stringResource(R.string.channels_add), style = ConcatType.title) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                Text(stringResource(R.string.channels_addNote), style = ConcatType.caption, color = ConcatColors.fgMuted)
                Row(horizontalArrangement = Arrangement.spacedBy(Spacing.sm)) {
                    ChoiceChip(stringResource(R.string.onboarding_greenScreen), selected = kind == 0, onClick = {
                        kind = 0
                        name = stringResource(R.string.onboarding_greenScreen)
                    })
                    ChoiceChip(stringResource(R.string.onboarding_minecraftClips), selected = kind == 1, onClick = {
                        kind = 1
                        name = stringResource(R.string.onboarding_minecraftClips)
                    })
                }
                OutlinedTextField(value = name, onValueChange = { name = it }, singleLine = true, label = { Text(stringResource(R.string.channels_channelName)) })
                if (error.isNotEmpty()) Text(error, style = ConcatType.caption, color = ConcatColors.danger)
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    model.makeChannel(if (kind == 0) "green-screen" else "minecraft", name)
                    onDismiss()
                },
                enabled = name.isNotBlank(),
            ) { Text(stringResource(R.string.start_create), color = ConcatColors.accent) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.common_cancel)) } },
    )
}

/**
 * The first-run choice, over the middle of the launch screen: what the
 * app will make. The two kinds of content answer it; the choice's own
 * channel arrives with the choice; and the follow-up is asked on the
 * same screen - tune every segment of the kind now, or take the defaults
 * as they stand.
 */
@Composable
fun OnboardingOverlay(model: ChannelsViewModel, onTune: () -> Unit) {
    var choosing by remember { mutableStateOf(false) }
    var followUp by remember { mutableStateOf<Pair<String, String>?>(null) }
    Box(Modifier.fillMaxWidth().height(360.dp).clip(RoundedCornerShape(Radii.xl)).background(ConcatColors.launchRaised), contentAlignment = Alignment.Center) {
        if (followUp == null) {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
                Text(
                    if (choosing) stringResource(R.string.onboarding_chooseWhatYouMake) else stringResource(R.string.onboarding_oneChoiceToBegin),
                    style = ConcatType.title,
                    color = ConcatColors.fg,
                )
                Text(
                    if (choosing) stringResource(R.string.onboarding_oneChoiceNote) else stringResource(R.string.onboarding_whatDoYouMake),
                    style = ConcatType.caption,
                    color = ConcatColors.fgMuted,
                )
                if (!choosing) {
                    TextButton(onClick = { choosing = true }) { Text(stringResource(R.string.onboarding_whatDoYouMake), color = ConcatColors.accent) }
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
                        KindCard(R.string.onboarding_greenScreen, R.string.onboarding_greenScreenNote) {
                            followUp = "green-screen" to stringResource(R.string.onboarding_greenScreen)
                        }
                        KindCard(R.string.onboarding_minecraftClips, R.string.onboarding_minecraftClipsNote) {
                            followUp = "minecraft" to stringResource(R.string.onboarding_minecraftClips)
                        }
                    }
                }
            }
        } else {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(Spacing.md)) {
                Text(stringResource(R.string.onboarding_tuneTitle), style = ConcatType.title, color = ConcatColors.fg)
                Text(stringResource(R.string.onboarding_tuneNote), style = ConcatType.caption, color = ConcatColors.fgMuted)
                Row(horizontalArrangement = Arrangement.spacedBy(Spacing.md)) {
                    TextButton(onClick = {
                        followUp?.let { (kind, words) -> model.makeChannel(kind, words) }
                        model.chosen()
                        onTune()
                    }) { Text(stringResource(R.string.onboarding_tuneEachSegment), color = ConcatColors.accent) }
                    TextButton(onClick = {
                        followUp?.let { (kind, words) -> model.makeChannel(kind, words) }
                        model.chosen()
                    }) { Text(stringResource(R.string.onboarding_defaultsFine), color = ConcatColors.fgMuted) }
                }
            }
        }
    }
}

/** One of the two kinds of content, as the first-run choice offers it. */
@Composable
private fun KindCard(title: Int, note: Int, onPick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(Radii.lg)).background(ConcatColors.launchPanel)
            .clickable(onClickLabel = stringResource(title), onClick = onPick)
            .padding(Spacing.md),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(40.dp).clip(CircleShape).background(ConcatColors.raised), contentAlignment = Alignment.Center) {
            ConcatIcon(ConcatIcons.Sparkle, tint = ConcatColors.accent, size = 18.dp)
        }
        Spacer(Modifier.width(Spacing.md))
        Column {
            Text(stringResource(title), style = ConcatType.label.copy(fontSize = ConcatType.body.fontSize), color = ConcatColors.fg)
            Text(stringResource(note), style = ConcatType.caption, color = ConcatColors.fgMuted, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
    }
}
