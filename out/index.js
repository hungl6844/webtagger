import init, {
    take_file,
    read_from_file,
    set_file,
    write_to_file,
} from './pkg/webtagger.js';

/** @typedef {{ mime_type: string, data: Uint8Array | number[] }} CoverFields */
/** @typedef {{ album?: string, album_artist?: string, cover?: CoverFields }} AlbumFields */
/** @typedef {{ title?: string, artist?: string, album?: AlbumFields }} TagFields */
/** @typedef {{ file: File | null, bytes: Uint8Array, mimeType: string, width: number, height: number }} CoverSource */

const COVER_SIZE = 300;
const COVER_MIME_TYPE = 'image/jpeg';
const COVER_QUALITY = 0.95;

const elements = {
    audioFile: document.getElementById('audio-file'),
    albumCover: document.getElementById('album-cover'),
    title: document.getElementById('title'),
    artist: document.getElementById('artist'),
    album: document.getElementById('album'),
    albumArtist: document.getElementById('album-artist'),
    coverPreview: document.getElementById('cover-preview'),
    form: document.getElementById('tag-form'),
    clearButton: document.getElementById('clear-button'),
    status: document.getElementById('status'),
    download: document.getElementById('download'),
};
const coverContext = elements.coverPreview.getContext('2d');

let downloadUrl = null;
let downloadName = '';
/** @type {CoverSource | null} */
let coverSource = null;

function getSelectedFile(input) {
    return input.files?.[0] || null;
}

function getErrorMessage(error, fallback) {
    const message = error?.message;
    return message ? String(message) : String(error || fallback);
}

function clearCoverPreview() {
    coverContext.clearRect(0, 0, elements.coverPreview.width, elements.coverPreview.height);
    elements.coverPreview.hidden = true;
    coverSource = null;
}

function drawCoverImage(source) {
    return new Promise((resolve, reject) => {
        const image = new Image();
        image.onload = () => {
            const canvas = elements.coverPreview;

            canvas.width = COVER_SIZE;
            canvas.height = COVER_SIZE;
            const scale = Math.min(COVER_SIZE / image.naturalWidth, COVER_SIZE / image.naturalHeight);
            const width = image.naturalWidth * scale;
            const height = image.naturalHeight * scale;
            const x = (COVER_SIZE - width) / 2;
            const y = (COVER_SIZE - height) / 2;

            coverContext.fillStyle = '#000';
            coverContext.fillRect(0, 0, COVER_SIZE, COVER_SIZE);
            coverContext.drawImage(image, x, y, width, height);
            canvas.hidden = false;
            resolve({ width: image.naturalWidth, height: image.naturalHeight });
        };
        image.onerror = () => reject(new Error('Unable to decode cover image.'));
        image.src = source;
    });
}

/** @param {Uint8Array | number[]} bytes @param {string} mimeType */
function bytesToBlobUrl(bytes, mimeType) {
    const binaryData = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
    return URL.createObjectURL(new Blob([binaryData], { type: mimeType }));
}

/** @param {string | undefined} mimeType @param {Uint8Array | number[] | undefined} coverBytes */
async function showCoverData(mimeType, coverBytes) {
    clearCoverPreview();
    if (!mimeType || !coverBytes) {
        return;
    }

    const bytes = coverBytes instanceof Uint8Array ? coverBytes : new Uint8Array(coverBytes);
    const objectUrl = bytesToBlobUrl(bytes, mimeType);
    try {
        const dimensions = await drawCoverImage(objectUrl);
        coverSource = { file: null, bytes, mimeType, ...dimensions };
    } finally {
        URL.revokeObjectURL(objectUrl);
    }
}

async function showCoverFile(file) {
    clearCoverPreview();
    if (!file || !file.type.startsWith('image/')) {
        return;
    }

    const bytes = await readBytes(file);
    const objectUrl = URL.createObjectURL(file);
    try {
        const dimensions = await drawCoverImage(objectUrl);
        coverSource = { file, bytes, mimeType: file.type, ...dimensions };
    } finally {
        URL.revokeObjectURL(objectUrl);
    }
}

function clearDownload() {
    if (downloadUrl) {
        URL.revokeObjectURL(downloadUrl);
        downloadUrl = null;
    }
    downloadName = '';
    elements.download.hidden = true;
}

function downloadUpdatedFile() {
    if (!downloadUrl) {
        return;
    }
    const link = document.createElement('a');
    link.href = downloadUrl;
    link.download = downloadName;
    link.click();
}

function setStatus(message, kind = '') {
    elements.status.textContent = message;
    elements.status.className = 'status';
    if (kind) {
        elements.status.classList.add(kind);
    }
}

function reportError(operation, error, fallback) {
    setStatus(getErrorMessage(error, fallback), 'error');
    console.error(`${operation} failed`, error);
}

/** @param {Blob} blob @returns {Promise<Uint8Array>} */
async function readBytes(blob) {
    return new Uint8Array(await blob.arrayBuffer());
}

function canvasToBlob() {
    return new Promise((resolve, reject) => {
        elements.coverPreview.toBlob((blob) => {
            if (blob) {
                resolve(blob);
            } else {
                reject(new Error('Unable to encode cover preview.'));
            }
        }, COVER_MIME_TYPE, COVER_QUALITY);
    });
}

/** @param {CoverFields | null} cover @returns {TagFields} */
function buildFields(cover) {
    const fields = {};

    const title = elements.title.value.trim();
    const artist = elements.artist.value.trim();
    const albumTitle = elements.album.value.trim();
    const albumArtist = elements.albumArtist.value.trim();

    if (title) {
        fields.title = title;
    }
    if (artist) {
        fields.artist = artist;
    }

    const album = {};
    if (albumTitle) {
        album.album = albumTitle;
    }
    if (albumArtist) {
        album.album_artist = albumArtist;
    }
    if (cover) {
        album.cover = cover;
    }
    if (Object.keys(album).length > 0) {
        fields.album = album;
    }

    return fields;
}

/** @param {TagFields} fields */
async function applyFields(fields) {
    elements.title.value = fields.title || '';
    elements.artist.value = fields.artist || '';
    elements.album.value = fields.album?.album || '';
    elements.albumArtist.value = fields.album?.album_artist || '';
    await showCoverData(fields.album?.cover?.mime_type, fields.album?.cover?.data);
}

function getCoverFile() {
    const coverFile = getSelectedFile(elements.albumCover);
    if (!coverFile) {
        return null;
    }
    if (!coverFile.type.startsWith('image/')) {
        throw new Error('Cover must be an image.');
    }
    return coverFile;
}

/** @param {File | null} coverFile @returns {Promise<CoverFields | null>} */
async function getCoverPayload(coverFile) {
    if (coverFile && (!coverSource || coverSource.file !== coverFile)) {
        await showCoverFile(coverFile);
    }

    if (!coverSource) {
        return null;
    }

    const isCompatible = coverSource.mimeType.toLowerCase() === COVER_MIME_TYPE
        && coverSource.width === COVER_SIZE
        && coverSource.height === COVER_SIZE;

    if (isCompatible) {
        return {
            bytes: coverSource.bytes,
            mimeType: coverSource.mimeType,
        };
    }

    const blob = await canvasToBlob();

    return {
        bytes: await readBytes(blob),
        mimeType: blob.type,
    };
}

async function loadAudioFile() {
    const audioFile = getSelectedFile(elements.audioFile);
    if (!audioFile) {
        return;
    }

    setStatus('Reading tags...', '');
    try {
        set_file(await readBytes(audioFile));
        /** @type {TagFields} */
        const fields = await read_from_file(audioFile.name);
        await applyFields(fields);
        setStatus('Tags loaded.');
    } catch (error) {
        reportError('read_from_file', error, 'Unable to read tags.');
    }
}

async function handleSubmit(event) {
    event.preventDefault();

    const audioFile = getSelectedFile(elements.audioFile);
    if (!audioFile) {
        setStatus('Choose an audio file first.', 'error');
        return;
    }

    setStatus('Reading files and calling Rust...', '');
    clearDownload();

    try {
        set_file(await readBytes(audioFile));
        const coverFile = getCoverFile();
        const cover = await getCoverPayload(coverFile);
        await write_to_file(audioFile.name, buildFields(cover && {
            mime_type: cover.mimeType,
            data: cover.bytes,
        }));
        const updatedBytes = take_file();

        const output = new Blob([updatedBytes], { type: audioFile.type || 'application/octet-stream' });
        downloadUrl = URL.createObjectURL(output);
        downloadName = `updated-${audioFile.name}`;
        elements.download.hidden = false;
        setStatus(`Rust returned ${updatedBytes.length} bytes. Download is ready.`, 'ok');
    } catch (error) {
        reportError('write_to_file', error, 'Unknown error');
    }
}

function resetForm() {
    elements.form.reset();
    clearCoverPreview();
    clearDownload();
    setStatus('Waiting for a file.');
}

async function run() {
    await init();
    setStatus('WASM loaded');

    elements.form.addEventListener('submit', handleSubmit);
    elements.clearButton.addEventListener('click', resetForm);
    elements.download.addEventListener('click', downloadUpdatedFile);

    elements.audioFile.addEventListener('change', () => {
        void loadAudioFile();
    });
    elements.albumCover.addEventListener('change', () => {
        void showCoverFile(getSelectedFile(elements.albumCover));
    });
}

void run();
