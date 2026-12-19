// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.concat.editor.ui.settings

import android.app.Application
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.compose.viewModel
import app.concat.editor.R
import app.concat.editor.api.ChannelCard
import app.concat.editor.api.PackageInfo
import app.concat.editor.api.Recipe
import app.concat.editor.concat
import app.concat.editor.ui.components.ChoiceChip
import app.concat.editor.ui.components.ValueSlider
import app.concat.editor.ui.icons.ConcatIcons
import app.concat.editor.ui.Palette
import app.concat.editor.ui.components.ConcatIcon
import app.concat.editor.ui.theme.ConcatColors
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * The Production page: what the app does to every video it makes of the
 * chosen channel - the frame, the fill or fit, the background, the
 * words, the music, the effects, the volumes - tuned here and applied
 * automatically by Generate, saved as it is changed, in the database.
 *
 * The default is *nothing done*: a channel that was never tuned makes
 * videos that are exactly the clips they were made of - the owner's own
 * rule, and this page is where it is changed from.
 */
class ProductionViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application.concat

    data class Ui(
        val channels: List<ChannelCard> = emptyList(),
        val channel: ChannelCard? = null,
        val recipe: Recipe = Recipe(),
        val effects: List<PackageInfo> = emptyList(),
        val error: String? = null,
    )

    private val _ui = MutableStateFlow(Ui())
    val ui: StateFlow<Ui> = _ui

    /** Reads the channels and the first one's recipe, and the effects the recipe can name. */
    fun load() {
        viewModelScope.launch {
            try {
                val channels = app.api.channelList()
                val channel = channels.firstOrNull { it.id == _ui.value.channel?.id } ?: channels.firstOrNull()
                var recipe = Recipe()
                if (channel != null) recipe = app.api.channelRecipe(channel.id)
                val effects = app.api.catalogue("effect") + app.api.catalogue("filter")
                _ui.update { it.copy(channels = channels, channel = channel, recipe = recipe, effects = effects) }
            } catch (error: Exception) {
                _ui.update { it.copy(error = error.message) }
            }
        }
    }

    /** Which channel's recipe the page tunes. */
    fun pick(channel: ChannelCard) {
        viewModelScope.launch {
            try {
                val recipe = app.api.channelRecipe(channel.id)
                _ui.update { it.copy(channel = channel, recipe = recipe) }
            } catch (error: Exception) {
                _ui.update { it.copy(channel = channel, error = error.message) }
            }
        }
    }

    /** The recipe, changed in one place and saved whole, one motion - as every save this app makes. */
    fun set(recipe: Recipe) {
        val channel = _ui.value.channel ?: return
        _ui.update { it.copy(recipe = recipe) }
        viewModelScope.launch {
            try {
                app.api.channelRecipeSet(channel.id, recipe)
            } catch (error: Exception) {
                _ui.update { it.copy(error = error.message) }
            }
        }
    }

    /** A picked file, copied in and kept as the `slot`'s asset - the background or the music. */
    fun keep(slot: String, uri: Uri) {
        val channel = _ui.value.channel ?: return
        viewModelScope.launch {
            try {
                val file = withContext(Dispatchers.IO) { copyIn(uri) }
                val recipe = app.api.channelRecipeKeep(channel.id, slot, file.absolutePath)
                _ui.update { it.copy(recipe = recipe) }
            } catch (error: Exception) {
                _ui.update { it.copy(error = error.message) }
            }
        }
    }

    /** The slot's asset cleared, in the recipe and on the disk. */
    fun clear(slot: String) {
        val held = _ui.value.recipe
        val next = when (slot) {
            "background" -> held.copy(background = null)
            else -> held.copy(music = null)
        }
        set(next)
    }

    /** Copies a picked file where the engine can read it: the app's own media folder, one file a pick. */
    private fun copyIn(uri: Uri): File {
        val resolver = getApplication<Application>().contentResolver
        var name = "picked-${System.currentTimeMillis()}"
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) name = it.getString(0) ?: name
        }
        val target = File(app.mediaDir, "${System.currentTimeMillis()}-${name.replace('/', '_')}")
        val input = resolver.openInputStream(uri) ?: throw IOException("The provider would not open $uri")
        input.use { stream -> target.outputStream().use { stream.copyTo(it, 1 shl 20) } }
        return target
    }

    fun dismissError() = _ui.update { it.copy(error = null) }
}

/**
 * The Production section of Settings: the channel chooser at its head,
 * then the recipe of the channel it names - every change saved the
 * moment it is made, so Generate applies what stands now. The phone's
 * own section: on the window this is the Settings sheet's Production
 * page.
 */
@Composable
fun ProductionSection(model: ProductionViewModel = viewModel()) {
    val ui by model.ui.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { model.load() }

    val pickBackground = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri != null) model.keep("background", uri)
    }
    val pickMusic = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) model.keep("music", uri)
    }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Heading(stringResource(R.string.settings_production))
        if (ui.channels.isEmpty()) {
            // A recipe is of a channel, and there is none: the first-run
            // choice makes one, and the page tunes it from then on.
            Text(stringResource(R.string.production_nothingChosen), color = Palette.text, fontSize = 14.sp)
            Text(stringResource(R.string.production_nothingChosenNote), color = Palette.muted, fontSize = 12.sp)
            return@Column
        }
        Text(stringResource(R.string.settings_productionHint), color = Palette.muted, fontSize = 12.sp)

        // The chooser: one chip a channel, the first one taken by default.
        if (ui.channels.isNotEmpty()) {
            Row(Modifier.horizontalScroll(androidx.compose.foundation.rememberScrollState()).padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (channel in ui.channels) {
                    ChoiceChip(channel.name, selected = channel.id == ui.channel?.id, onClick = { model.pick(channel) })
                }
            }
        }

        // The picture: the frame, the fill or fit, the background, the volume.
        Heading(stringResource(R.string.production_thePicture))
        Text(stringResource(R.string.production_thePictureHint), color = Palette.muted, fontSize = 12.sp)
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            ChoiceChip(stringResource(R.string.production_defaultFrame), selected = ui.recipe.width == 0 && ui.recipe.height == 0, onClick = {
                model.set(ui.recipe.copy(width = 0, height = 0))
            })
            ChoiceChip(stringResource(R.string.production_shortsShape), selected = ui.recipe.width == 1080 && ui.recipe.height == 1920, onClick = {
                model.set(ui.recipe.copy(width = 1080, height = 1920))
            })
        }
        if (ui.recipe.width != 0 || ui.recipe.height != 0) {
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                ChoiceChip(stringResource(R.string.production_fill), selected = ui.recipe.fill, onClick = {
                    model.set(ui.recipe.copy(fill = true))
                })
                ChoiceChip(stringResource(R.string.production_fit), selected = !ui.recipe.fill, onClick = {
                    model.set(ui.recipe.copy(fill = false))
                })
            }
        }

        // The background: kept, replaced or none.
        SlotRow(
            icon = ConcatIcons.Image,
            title = if (ui.recipe.background != null) (ui.recipe.background?.name ?: "") else stringResource(R.string.production_nothingChosen),
            chooseLabel = if (ui.recipe.background == null) stringResource(R.string.production_chooseBackground) else stringResource(R.string.production_pictureAndVideo),
            onChoose = { pickBackground.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageAndVideo)) },
            onClear = { model.clear("background") },
            clearLabel = stringResource(R.string.production_nothingChosen),
        )

        // The music: kept, replaced or none.
        SlotRow(
            icon = ConcatIcons.Music,
            title = if (ui.recipe.music != null) (ui.recipe.music?.name ?: "") else stringResource(R.string.production_noMusic),
            chooseLabel = if (ui.recipe.music == null) stringResource(R.string.production_chooseMusic) else stringResource(R.string.production_replaceMusic),
            onChoose = { pickMusic.launch(arrayOf("audio/*")) },
            onClear = { model.clear("music") },
            clearLabel = stringResource(R.string.production_noMusic),
        )

        ValueSlider(stringResource(R.string.production_musicVolume), ui.recipe.musicVolume.toFloat(), 0f..1f, ::percent, onChange = { model.set(ui.recipe.copy(musicVolume = it.toDouble())) })
        ValueSlider(stringResource(R.string.production_clipVolume), ui.recipe.clipVolume.toFloat(), 0f..1f, ::percent, onChange = { model.set(ui.recipe.copy(clipVolume = it.toDouble())) })

        // The words: a row each, over every segment, over everything, for its whole length.
        Heading(stringResource(R.string.production_theWords))
        Text(stringResource(R.string.production_theWordsHint), color = Palette.muted, fontSize = 12.sp)
        for ((at, text) in ui.recipe.texts.withIndex()) {
            TextRow(
                text = text.content,
                onText = { content -> model.set(ui.recipe.copy(texts = ui.recipe.texts.mapIndexed { i, held -> if (i == at) held.copy(content = content) else held })) },
                offsetY = text.offsetY.toFloat(),
                onOffset = { offset -> model.set(ui.recipe.copy(texts = ui.recipe.texts.mapIndexed { i, held -> if (i == at) held.copy(offsetY = offset.toDouble()) else held })) },
                fontSize = text.fontSize.toFloat(),
                onSize = { size -> model.set(ui.recipe.copy(texts = ui.recipe.texts.mapIndexed { i, held -> if (i == at) held.copy(fontSize = size.toDouble()) else held })) },
                onRemove = { model.set(ui.recipe.copy(texts = ui.recipe.texts.filterIndexed { i, _ -> i != at })) },
            )
        }
        TextButton(onClick = { model.set(ui.recipe.copy(texts = ui.recipe.texts + newOverlay())) }) {
            Text(stringResource(R.string.production_addText), color = Palette.accent)
        }

        // The effects: every effect and filter the app holds, applied to the whole segment at its package's own defaults.
        Heading(stringResource(R.string.production_theEffects))
        Text(stringResource(R.string.production_theEffectsHint), color = Palette.muted, fontSize = 12.sp)
        LazyColumn(Modifier.height(((ui.effects.size + 2) / 3 * 40 + 40).coerceAtMost(240).dp)) {
            val rows = ui.effects.chunked(3)
            items(rows.size) { row ->
                Row(Modifier.padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (effect in rows[row]) {
                        val held = effect.id in ui.recipe.effects
                        ChoiceChip(
                            effect.name,
                            selected = held,
                            onClick = {
                                val next = if (held) ui.recipe.effects - effect.id else ui.recipe.effects + effect.id
                                model.set(ui.recipe.copy(effects = next))
                            },
                            modifier = Modifier.weight(1f),
                        )
                    }
                    for (pad in rows[row].size until 3) {
                        Spacer(Modifier.weight(1f))
                    }
                }
            }
        }
    }

    ui.error?.let { message ->
        androidx.compose.material3.AlertDialog(
            onDismissRequest = model::dismissError,
            confirmButton = { TextButton(onClick = model::dismissError) { Text(stringResource(R.string.phoneCommon_ok)) } },
            text = { Text(message) },
        )
    }
}

/** One of the recipe's two asset slots: what it holds, the way to change it, and the way to empty it. */
@Composable
private fun SlotRow(icon: androidx.compose.ui.graphics.vector.ImageVector, title: String, chooseLabel: String, onChoose: () -> Unit, onClear: () -> Unit, clearLabel: String) {
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(Palette.surface).padding(12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ConcatIcon(icon, tint = Palette.accent, size = 20.dp)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(title, color = Palette.text, fontSize = 14.sp, maxLines = 1)
        }
        OutlinedButton(onClick = onChoose) { Text(chooseLabel, fontSize = 12.sp) }
        if (title != clearLabel) {
            TextButton(onClick = onClear) { Text(clearLabel, color = Palette.accent, fontSize = 12.sp) }
        }
    }
}

/** One text overlay: its words, its place, its size, and its way out. */
@Composable
private fun TextRow(text: String, onText: (String) -> Unit, offsetY: Float, onOffset: (Float) -> Unit, fontSize: Float, onSize: (Float) -> Unit, onRemove: () -> Unit) {
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(Palette.surface).padding(12.dp)) {
        OutlinedTextField(
            value = text,
            onValueChange = onText,
            label = { Text(stringResource(R.string.production_yourWords)) },
            modifier = Modifier.fillMaxWidth(),
        )
        ValueSlider(stringResource(R.string.production_place), offsetY, -3f..3f, ::percent, onChange = onOffset)
        ValueSlider(stringResource(R.string.common_size), fontSize, 0.03f..0.2f, ::percent, onChange = onSize)
        TextButton(onClick = onRemove) { Text(stringResource(R.string.production_removeText), color = ConcatColors.danger) }
    }
}

@Composable
private fun Heading(text: String) =
    Text(text, color = Palette.muted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.padding(top = 16.dp, bottom = 4.dp))

private fun percent(value: Float): String = "${(value * 100).toInt()}%"

/** A fresh overlay, the same defaults the engine's own page opens on. */
private fun newOverlay() = app.concat.editor.api.RecipeOverlay(content = "", offsetY = 0.0, fontSize = 0.09, color = listOf(255, 255, 255, 255))
