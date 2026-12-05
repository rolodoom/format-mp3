use clap::Parser;
use id3::{Tag, TagLike, Version};
use regex::Regex;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(
    name = "format-mp3",
    about = "Format MP3 ID3 artist and title tags using Spanish orthography rules."
)]
struct Args {
    /// Path to the folder containing MP3 files
    folder: PathBuf,

    /// Include subdirectories when scanning for MP3 files
    #[arg(short, long)]
    recursive: bool,

    /// Write changes to disk (runs in dry-run mode by default)
    #[arg(long)]
    apply: bool,
}

fn artist_lowercase_words() -> HashSet<&'static str> {
    [
        "a", "al", "con", "contra", "da", "das", "de", "del", "des", "do", "dos", "e", "el", "en",
        "entre", "hacia", "hasta", "la", "las", "los", "o", "para", "por", "según", "sin", "sobre",
        "u", "un", "una", "unas", "unos", "van", "von", "y",
    ]
    .into_iter()
    .collect()
}

fn acronyms() -> HashSet<&'static str> {
    [
        "DJ", "MC", "TV", "EP", "LP", "CD", "DVD", "VHS", "FM", "AM", "USA", "EEUU", "UK", "NY",
        "PR", "RD", "MX", "CO", "AR", "CL", "VIP", "BPM", "OST", "BSO", "MTV", "HBO", "BBC", "AC",
        "DC", "HD", "4K", "R&B", "EDM", "IDM", "SKA", "SOS", "ADN", "ONU", "FBI", "CIA",
    ]
    .into_iter()
    .collect()
}

fn roman_context_words() -> HashSet<&'static str> {
    [
        "parte",
        "part",
        "vol",
        "vol.",
        "volumen",
        "capítulo",
        "capitulo",
        "siglo",
        "rey",
        "reyes",
        "papa",
        "juan",
        "carlos",
        "luis",
        "felipe",
        "alfonso",
        "enrique",
        "fernando",
        "benedicto",
        "pío",
        "pio",
        "león",
        "leon",
    ]
    .into_iter()
    .collect()
}

fn proper_nouns() -> HashSet<&'static str> {
    [
        "dios",
        "jesús",
        "jesucristo",
        "cristo",
        "maría",
        "virgen",
        "navidad",
        "nochebuena",
        "nochevieja",
        "pascua",
        "cuaresma",
        "américa",
        "latinoamérica",
        "hispanoamérica",
        "iberoamérica",
        "europa",
        "áfrica",
        "asia",
        "españa",
        "méxico",
        "mejico",
        "colombia",
        "argentina",
        "chile",
        "perú",
        "venezuela",
        "cuba",
        "ecuador",
        "bolivia",
        "uruguay",
        "paraguay",
        "guatemala",
        "honduras",
        "nicaragua",
        "panamá",
        "salvador",
        "dominicana",
        "brasil",
        "francia",
        "italia",
        "alemania",
        "inglaterra",
        "rusia",
        "japón",
        "china",
        "andalucía",
        "cataluña",
        "galicia",
        "caribe",
        "bogotá",
        "medellín",
        "cali",
        "barranquilla",
        "cartagena",
        "madrid",
        "barcelona",
        "sevilla",
        "valencia",
        "granada",
        "bilbao",
        "buenos",
        "aires",
        "córdoba",
        "rosario",
        "mendoza",
        "lima",
        "cusco",
        "cuzco",
        "santiago",
        "valparaíso",
        "caracas",
        "maracaibo",
        "habana",
        "quito",
        "guayaquil",
        "montevideo",
        "asunción",
        "guadalajara",
        "monterrey",
        "puebla",
        "tijuana",
        "oaxaca",
        "veracruz",
        "acapulco",
        "cancún",
        "parís",
        "londres",
        "roma",
        "venecia",
        "berlín",
        "nueva",
        "york",
        "miami",
        "california",
        "texas",
        "hollywood",
        "brooklyn",
        "bronx",
        "manhattan",
        "san",
        "josé",
        "juan",
        "pedro",
        "carlos",
        "luis",
        "miguel",
        "antonio",
        "francisco",
        "manuel",
        "javier",
        "daniel",
        "alejandro",
        "pablo",
        "diego",
        "andrés",
        "fernando",
        "jorge",
        "ricardo",
        "roberto",
        "eduardo",
        "sergio",
        "raúl",
        "martín",
        "mateo",
        "sebastián",
        "nicolás",
        "gabriel",
        "rafael",
        "ana",
        "laura",
        "carmen",
        "lucía",
        "sofía",
        "elena",
        "paula",
        "sara",
        "marta",
        "andrea",
        "claudia",
        "patricia",
        "teresa",
        "julia",
        "isabel",
        "valentina",
        "camila",
        "daniela",
        "natalia",
        "carolina",
        "gabriela",
        "mariana",
        "valeria",
        "adriana",
        "verónica",
        "silvia",
        "beatriz",
        "rocío",
        "alicia",
        "irene",
        "cristina",
        "monica",
        "mónica",
        "lola",
        "lupe",
        "guadalupe",
        "dolores",
        "soledad",
        "mercedes",
        "juana",
        "antonia",
        "frida",
        "selena",
        "shakira",
        "celia",
        "ráquira",
    ]
    .into_iter()
    .collect()
}

fn multiword_proper_nouns() -> HashSet<(&'static str, &'static str)> {
    [
        ("buenos", "aires"),
        ("nueva", "york"),
        ("puerto", "rico"),
        ("costa", "rica"),
        ("el", "salvador"),
        ("república", "dominicana"),
        ("san", "juan"),
        ("san", "josé"),
        ("santa", "marta"),
        ("santa", "cruz"),
        ("semana", "santa"),
    ]
    .into_iter()
    .collect()
}

fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn capitalize_first_letter(token: &str) -> String {
    let mut result = String::with_capacity(token.len());
    let mut capitalized = false;
    for ch in token.chars() {
        if !capitalized && ch.is_alphabetic() {
            for up in ch.to_uppercase() {
                result.push(up);
            }
            capitalized = true;
        } else {
            for low in ch.to_lowercase() {
                result.push(low);
            }
        }
    }
    result
}

fn split_affixes(word: &str) -> (&str, &str, &str) {
    let leading = |c: char| matches!(c, '¿' | '¡' | '(' | '"' | '\'' | '«' | '[' | '{');
    let trailing = |c: char| {
        matches!(
            c,
            '?' | '!' | '.' | ',' | ':' | ';' | ')' | '"' | '\'' | '»' | ']' | '}'
        )
    };

    let start = word
        .char_indices()
        .find(|&(_, c)| !leading(c))
        .map(|(i, _)| i)
        .unwrap_or(word.len());

    let end = word[start..]
        .char_indices()
        .rev()
        .find(|&(_, c)| !trailing(c))
        .map(|(i, c)| start + i + c.len_utf8())
        .unwrap_or(start);

    (&word[..start], &word[start..end], &word[end..])
}

fn is_roman_numeral(token: &str, prev_word_lower: &str, roman_re: &Regex) -> bool {
    let upper = token.to_uppercase();
    if upper.is_empty() || !roman_re.is_match(&upper) {
        return false;
    }
    let ctx = roman_context_words();
    if upper.chars().count() == 1 {
        return ctx.contains(prev_word_lower);
    }
    if matches!(
        upper.as_str(),
        "MI" | "DI" | "VI" | "LI" | "SI" | "NO" | "LA" | "EL"
    ) {
        return ctx.contains(prev_word_lower);
    }
    true
}

fn is_dotted_initials(core: &str) -> bool {
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() > 1
        && parts.last() == Some(&"")
        && parts[..parts.len() - 1]
            .iter()
            .all(|p| p.chars().count() == 1 && p.chars().all(|c| c.is_alphabetic()))
}

fn format_title_word(
    word: &str,
    capitalize_next: bool,
    force_proper: bool,
    prev_word_lower: &str,
    roman_re: &Regex,
) -> String {
    if word.contains('-') && !word.starts_with('-') && !word.ends_with('-') {
        return word
            .split('-')
            .enumerate()
            .map(|(i, part)| {
                format_title_word(
                    part,
                    capitalize_next && i == 0,
                    force_proper,
                    prev_word_lower,
                    roman_re,
                )
            })
            .collect::<Vec<_>>()
            .join("-");
    }

    let (prefix, core, suffix) = split_affixes(word);
    if core.is_empty() {
        return word.to_string();
    }

    let core_upper = core.to_uppercase();
    let core_lower = core.to_lowercase();
    let acro = acronyms();
    let proper = proper_nouns();

    let new_core = match core_lower.as_str() {
        "feat" | "feat." => "feat.".to_string(),
        "ft" | "ft." => "ft.".to_string(),
        _ if is_dotted_initials(core) => core_upper,
        _ if acro.contains(core_upper.as_str())
            || is_roman_numeral(core, prev_word_lower, roman_re) =>
        {
            core_upper
        }
        _ if capitalize_next || force_proper || proper.contains(core_lower.as_str()) => {
            capitalize_first_letter(core)
        }
        _ => core_lower,
    };

    format!("{prefix}{new_core}{suffix}")
}

fn format_title_es(text: &str, roman_re: &Regex, end_punct_re: &Regex) -> String {
    let cleaned = normalize_whitespace(text);
    if cleaned.is_empty() {
        return cleaned;
    }

    let words: Vec<&str> = cleaned.split(' ').collect();
    let cleaned_lowers: Vec<String> = words
        .iter()
        .map(|w| split_affixes(w).1.to_lowercase())
        .collect();

    let multi = multiword_proper_nouns();
    let mut proper_indices = HashSet::new();
    for i in 0..cleaned_lowers.len().saturating_sub(1) {
        if multi.contains(&(cleaned_lowers[i].as_str(), cleaned_lowers[i + 1].as_str())) {
            proper_indices.insert(i);
            proper_indices.insert(i + 1);
        }
    }

    let mut formatted = Vec::with_capacity(words.len());
    let mut capitalize_next = true;

    for (idx, word) in words.iter().enumerate() {
        let (prefix, _, suffix) = split_affixes(word);
        let prev_lower = if idx > 0 {
            cleaned_lowers[idx - 1].as_str()
        } else {
            ""
        };

        if prefix
            .chars()
            .any(|c| matches!(c, '(' | '[' | '{' | '"' | '«'))
        {
            capitalize_next = true;
        }

        let fw = format_title_word(
            word,
            capitalize_next,
            proper_indices.contains(&idx),
            prev_lower,
            roman_re,
        );
        formatted.push(fw);

        capitalize_next = end_punct_re.is_match(suffix);
    }

    formatted.join(" ")
}

fn format_artist_word(
    word: &str,
    is_first: bool,
    prev_word_lower: &str,
    roman_re: &Regex,
) -> String {
    if word.contains('-') && !word.starts_with('-') && !word.ends_with('-') {
        return word
            .split('-')
            .enumerate()
            .map(|(i, part)| {
                format_artist_word(part, is_first && i == 0, prev_word_lower, roman_re)
            })
            .collect::<Vec<_>>()
            .join("-");
    }

    if word.contains('\'') || word.contains('’') {
        let sep = if word.contains('\'') { '\'' } else { '’' };
        return word
            .split(sep)
            .map(capitalize_first_letter)
            .collect::<Vec<_>>()
            .join(&sep.to_string());
    }

    let (prefix, core, suffix) = split_affixes(word);
    if core.is_empty() {
        return word.to_string();
    }

    let core_upper = core.to_uppercase();
    let core_lower = core.to_lowercase();
    let acro = acronyms();
    let lower_words = artist_lowercase_words();

    let new_core = if is_dotted_initials(core) {
        core_upper
    } else if acro.contains(core_upper.as_str())
        || is_roman_numeral(core, prev_word_lower, roman_re)
    {
        core_upper
    } else if !is_first && lower_words.contains(core_lower.as_str()) {
        core_lower
    } else {
        capitalize_first_letter(core)
    };

    format!("{prefix}{new_core}{suffix}")
}

fn format_artist_es(text: &str, roman_re: &Regex, sep_re: &Regex) -> String {
    let cleaned = normalize_whitespace(text);
    if cleaned.is_empty() {
        return cleaned;
    }

    let mut output = String::new();
    let mut last_end = 0;

    for m in sep_re.find_iter(&cleaned) {
        let segment = &cleaned[last_end..m.start()];
        if !segment.is_empty() {
            output.push_str(&format_artist_segment(segment, roman_re));
        }

        let sep_trimmed = m.as_str().trim();
        let sep_low = sep_trimmed.to_lowercase();
        match sep_low.as_str() {
            "y" | "e" => output.push_str(&format!(" {sep_low} ")),
            "feat" | "feat." => output.push_str(" feat. "),
            "ft" | "ft." => output.push_str(" ft. "),
            "," => output.push_str(", "),
            _ => output.push_str(&format!(" {sep_trimmed} ")),
        }

        last_end = m.end();
    }

    let tail = &cleaned[last_end..];
    if !tail.is_empty() {
        output.push_str(&format_artist_segment(tail, roman_re));
    }

    normalize_whitespace(&output)
}

fn format_artist_segment(segment: &str, roman_re: &Regex) -> String {
    let words: Vec<&str> = segment.split(' ').filter(|w| !w.is_empty()).collect();
    let mut formatted = Vec::with_capacity(words.len());
    for (i, w) in words.iter().enumerate() {
        let prev_low = if i > 0 {
            words[i - 1].to_lowercase()
        } else {
            String::new()
        };
        formatted.push(format_artist_word(w, i == 0, &prev_low, roman_re));
    }
    formatted.join(" ")
}

fn collect_mp3_files(folder: &Path, recursive: bool) -> Vec<PathBuf> {
    let max_depth = if recursive { usize::MAX } else { 1 };
    let mut files: Vec<PathBuf> = WalkDir::new(folder)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("mp3"))
                .unwrap_or(false)
        })
        .map(|e| e.into_path())
        .collect();
    files.sort();
    files
}

fn main() {
    let args = Args::parse();
    let roman_re =
        Regex::new(r"^(?i)(M{0,3})(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3})$").unwrap();
    let end_punct_re = Regex::new(r"([?!:]|\.\.\.)$").unwrap();
    let sep_re =
        Regex::new(r"(?i)(\s*[,/&]\s*|\s+y\s+|\s+e\s+|\s+feat\.?\s+|\s+ft\.?\s+)").unwrap();

    let files = collect_mp3_files(&args.folder, args.recursive);
    if files.is_empty() {
        println!("No .mp3 files found.");
        return;
    }

    for file_path in files {
        let mut tag = Tag::read_from_path(&file_path).unwrap_or_else(|_| Tag::new());

        let current_artist = tag.artist().unwrap_or("").to_string();
        let current_title = tag.title().unwrap_or("").to_string();

        let new_artist = if current_artist.is_empty() {
            String::new()
        } else {
            format_artist_es(&current_artist, &roman_re, &sep_re)
        };
        let new_title = if current_title.is_empty() {
            String::new()
        } else {
            format_title_es(&current_title, &roman_re, &end_punct_re)
        };

        let artist_changed = !current_artist.is_empty() && new_artist != current_artist;
        let title_changed = !current_title.is_empty() && new_title != current_title;

        if artist_changed || title_changed {
            let fname = file_path.file_name().unwrap_or_default().to_string_lossy();
            println!("\nFile: {fname}");
            if artist_changed {
                println!("  Artist: '{current_artist}' -> '{new_artist}'");
                tag.set_artist(new_artist);
            }
            if title_changed {
                println!("  Title : '{current_title}' -> '{new_title}'");
                tag.set_title(new_title);
            }

            if args.apply {
                if let Err(err) = tag.write_to_path(&file_path, Version::Id3v23) {
                    eprintln!("  Error writing {}: {err}", file_path.display());
                }
            }
        }
    }

    if !args.apply {
        println!("\n[Dry run] No files were modified. Pass --apply to save changes.");
    }
}
