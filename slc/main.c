// SoulFu LANguage converter.
//
// Language source files (language/*.txt) are UTF-8 text with one phrase per line:
//
//     # comment
//     KEY = text
//     KEY = "text with spaces at either end "
//
// ENGLISH.txt is the master list: a key's phrase number is its position in that file
// (from 1).  A translation has the same keys in any order; a key it leaves out falls
// back to the English phrase.  The game's .LAN files hold the phrases by number, in the
// game font's 8-bit codes (see the character table below).  See language/README.md
// and lan-format.txt.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#define PATH_LEN	(1024)
#define MAX_KEY_LEN	(64)
#define MAX_TEXT	(1024)

enum ErrCode
{
	EC_NONE,
	EC_NOACTION,
	EC_NOFILE,
	EC_BADARGS,
	EC_BADINPUT
};

enum Action
{
	A_NONE,
	A_HELP,
	A_TO_TXT,
	A_TO_LAN,
	A_DEFINES,
	A_BOOK
};

struct Phrase
{
	char key[MAX_KEY_LEN];
	unsigned char text[MAX_TEXT];	// in font codes
	char source[MAX_TEXT];		// as written in the file (UTF-8), for messages
	int max_length;			// 0 = no limit (only from the master file)
	int line;
	int set;
};

struct PhraseList
{
	struct Phrase *phrases;
	int count;
};

static char output_path[PATH_LEN] = "";
static char input_path[PATH_LEN] = "";
static char base_path[PATH_LEN] = "";
static char fonts_path[PATH_LEN] = "";
static char language_name[MAX_KEY_LEN] = "";
static enum Action action = A_NONE;
static int error_count = 0;

static void write_big_endian(unsigned char dst[4], unsigned int n)
{
	dst[0] = (n >> 24) & 0xff;
	dst[1] = (n >> 16) & 0xff;
	dst[2] = (n >> 8) & 0xff;
	dst[3] = (n >> 0) & 0xff;
}

static unsigned int read_big_endian(const unsigned char src[4])
{
	return ((unsigned int)src[0] << 24) | ((unsigned int)src[1] << 16) |
		((unsigned int)src[2] << 8) | (unsigned int)src[3];
}

// --- The game font ----------------------------------------------------------
//
// datadir/=ASCII.PCX has 16x16 glyphs: ASCII 32-126, (c) at 127, Polish letters at
// 0xD0-0xD9, Latin-1 lowercase letters at 0xE0-0xFF, inverted ! and ? at their
// Latin-1 places, and accented capitals (made by language/make_fonts.py) at
// 0xC0-0xCF, where Latin-1 has them, and in free codes from 0x90; ß is at 0xA4.  Characters the
// font lacks fall back to plain letters (Æ as AE, Œ as OE).

struct FontChar
{
	unsigned int code_point;
	const char *font;	// font codes to write
	const char *plain;	// in ASCII, for a font without the letter (the books)
};

static const struct FontChar font_chars[] = {
	{ 0x00A9, "\x7F", "(c)" },				// (c)
	{ 0x00A1, "\xA1", "!" }, { 0x00BF, "\xBF", "?" },	// inverted ! ?
	// Polish
	{ 0x0105, "\xD0", "a" }, { 0x0107, "\xD1", "c" }, { 0x0119, "\xD2", "e" }, { 0x0142, "\xD3", "l" },
	{ 0x0144, "\xD4", "n" }, { 0x015B, "\xD5", "s" }, { 0x017A, "\xD6", "z" }, { 0x017C, "\xD7", "z" },
	{ 0x0141, "\xD8", "L" }, { 0x017B, "\xD9", "Z" },
	{ 0x0104, "\x9C", "A" }, { 0x0106, "\x9D", "C" }, { 0x0118, "\x9E", "E" }, { 0x0143, "\x9F", "N" },
	{ 0x015A, "\xA2", "S" }, { 0x0179, "\xA3", "Z" },
	// Latin-1 capitals
	{ 0x00C0, "\xC0", "A" }, { 0x00C1, "\xC1", "A" }, { 0x00C2, "\xC2", "A" }, { 0x00C3, "\xC3", "A" },
	{ 0x00C4, "\xC4", "Ae" }, { 0x00C5, "\xC5", "A" }, { 0x00C6, "AE", "AE" }, { 0x00C7, "\xC7", "C" },
	{ 0x00C8, "\xC8", "E" }, { 0x00C9, "\xC9", "E" }, { 0x00CA, "\xCA", "E" }, { 0x00CB, "\xCB", "E" },
	{ 0x00CC, "\xCC", "I" }, { 0x00CD, "\xCD", "I" }, { 0x00CE, "\xCE", "I" }, { 0x00CF, "\xCF", "I" },
	{ 0x00D1, "\x90", "N" }, { 0x00D2, "\x91", "O" }, { 0x00D3, "\x92", "O" }, { 0x00D4, "\x93", "O" },
	{ 0x00D5, "\x94", "O" }, { 0x00D6, "\x95", "Oe" }, { 0x00D8, "O", "O" }, { 0x00D9, "\x96", "U" },
	{ 0x00DA, "\x97", "U" }, { 0x00DB, "\x98", "U" }, { 0x00DC, "\x99", "Ue" }, { 0x00DD, "\x9A", "Y" },
	{ 0x0178, "\x9B", "Y" }, { 0x00DF, "\xA4", "ss" }, { 0x0152, "OE", "OE" }, { 0x0153, "oe", "oe" },
	// Punctuation
	{ 0x00A0, " ", " " }, { 0x2018, "'", "'" }, { 0x2019, "'", "'" }, { 0x201C, "\"", "\"" },
	{ 0x201D, "\"", "\"" }, { 0x201E, "\"", "\"" }, { 0x00AB, "\"", "\"" }, { 0x00BB, "\"", "\"" },
	{ 0x2013, "-", "-" }, { 0x2014, "-", "-" }, { 0x2026, "...", "..." },
};

static const struct FontChar *find_font_char(unsigned int c)
{
	for (size_t i = 0; i < sizeof(font_chars) / sizeof(font_chars[0]); ++i)
	{
		if (font_chars[i].code_point == c)
			return &font_chars[i];
	}
	return NULL;
}

// Latin-1 lowercase letters that the font has at their Latin-1 codes (0xF7, the
// division sign, is not one of them).
static int font_has_latin1(unsigned int c)
{
	return c >= 0xE0 && c <= 0xFF && c != 0xF7;
}

// Appends the font codes for one character; returns 0 if the font can't show it.
static int put_font_char(unsigned int c, unsigned char *out, int *length)
{
	const char *codes = NULL;
	char single[2] = { 0, 0 };

	if ((c >= 32 && c < 127) || font_has_latin1(c))
	{
		single[0] = (char) c;
		codes = single;
	}
	else if (find_font_char(c))
		codes = find_font_char(c)->font;
	if (!codes)
		return 0;
	while (*codes && *length < MAX_TEXT - 1)
		out[(*length)++] = (unsigned char) *codes++;
	return 1;
}

// Decodes one UTF-8 character; returns its length or 0 if it's malformed.
static int utf8_decode(const unsigned char *s, unsigned int *c)
{
	if (s[0] < 0x80) { *c = s[0]; return 1; }
	if ((s[0] & 0xE0) == 0xC0 && (s[1] & 0xC0) == 0x80)
	{
		*c = ((s[0] & 0x1F) << 6) | (s[1] & 0x3F);
		return 2;
	}
	if ((s[0] & 0xF0) == 0xE0 && (s[1] & 0xC0) == 0x80 && (s[2] & 0xC0) == 0x80)
	{
		*c = ((s[0] & 0x0F) << 12) | ((s[1] & 0x3F) << 6) | (s[2] & 0x3F);
		return 3;
	}
	return 0;
}

// Number of characters the game draws for a phrase in font codes.
static int font_length(const unsigned char *text)
{
	return (int) strlen((const char *) text);
}

// --- Reading language files ---------------------------------------------------

static void file_error(const char *path, int line, const char *message, const char *detail)
{
	printf("ERROR:  %s:%d: %s%s%s\n", path, line, message, detail ? " " : "", detail ? detail : "");
	++error_count;
}

static struct Phrase *find_phrase(struct PhraseList *list, const char *key)
{
	for (int i = 0; i < list->count; ++i)
	{
		if (!strcmp(list->phrases[i].key, key))
			return &list->phrases[i];
	}
	return NULL;
}

// Reads a language file.  is_master allows KEY[n] length limits.
static int read_language(const char *path, struct PhraseList *list, int is_master)
{
	FILE *input = fopen(path, "rb");
	if (!input)
	{
		printf("ERROR:  Cannot open %s\n", path);
		++error_count;
		return -1;
	}

	char raw[MAX_TEXT * 4];
	int line_number = 0;
	list->phrases = NULL;
	list->count = 0;
	while (fgets(raw, sizeof(raw), input))
	{
		++line_number;
		size_t length = strlen(raw);
		while (length > 0 && (raw[length - 1] == '\n' || raw[length - 1] == '\r'))
			raw[--length] = '\0';
		if (line_number == 1 && !strncmp(raw, "\xEF\xBB\xBF", 3))
			memmove(raw, raw + 3, strlen(raw + 3) + 1);

		char *p = raw;
		while (*p == ' ' || *p == '\t')
			++p;
		if (*p == '\0' || *p == '#')
			continue;

		// KEY or KEY[max]
		char key[MAX_KEY_LEN];
		int k = 0;
		while ((isupper((unsigned char) *p) || isdigit((unsigned char) *p) || *p == '_') && k < MAX_KEY_LEN - 1)
			key[k++] = *p++;
		key[k] = '\0';
		if (k == 0 || !isupper((unsigned char) key[0]))
		{
			file_error(path, line_number, "expected KEY = text", NULL);
			continue;
		}
		int max_length = 0;
		if (*p == '[')
		{
			char *end;
			max_length = (int) strtol(p + 1, &end, 10);
			if (!is_master || *end != ']' || max_length <= 0)
			{
				file_error(path, line_number, "bad length limit for", key);
				continue;
			}
			p = end + 1;
		}
		while (*p == ' ' || *p == '\t')
			++p;
		if (*p != '=')
		{
			file_error(path, line_number, "expected = after", key);
			continue;
		}
		++p;
		if (*p == ' ')
			++p;

		// Optional quotes keep spaces at either end.
		size_t value_length = strlen(p);
		while (value_length > 0 && (p[value_length - 1] == ' ' || p[value_length - 1] == '\t'))
			p[--value_length] = '\0';
		if (value_length >= 2 && p[0] == '"' && p[value_length - 1] == '"')
		{
			p[value_length - 1] = '\0';
			++p;
		}

		if (find_phrase(list, key))
		{
			file_error(path, line_number, "duplicate key", key);
			continue;
		}
		list->phrases = realloc(list->phrases, (list->count + 1) * sizeof(struct Phrase));
		struct Phrase *phrase = &list->phrases[list->count++];
		memset(phrase, 0, sizeof(*phrase));
		strcpy(phrase->key, key);
		phrase->max_length = max_length;
		phrase->line = line_number;
		phrase->set = 1;

		snprintf(phrase->source, sizeof(phrase->source), "%s", p);
		int out_length = 0;
		const unsigned char *s = (const unsigned char *) p;
		while (*s)
		{
			unsigned int c;
			int n;

			// \xNN is a raw font code (like the coin at 07), \\ a backslash.
			if (s[0] == '\\' && s[1] == '\\')
			{
				if (out_length < MAX_TEXT - 1)
					phrase->text[out_length++] = '\\';
				s += 2;
				continue;
			}
			if (s[0] == '\\' && s[1] == 'x' && isxdigit(s[2]) && isxdigit(s[3]))
			{
				char hex[3] = { (char) s[2], (char) s[3], 0 };
				unsigned int code = (unsigned int) strtol(hex, NULL, 16);
				if (code == 0)
					file_error(path, line_number, "\\x00 can't be in a phrase:", key);
				else if (out_length < MAX_TEXT - 1)
					phrase->text[out_length++] = (unsigned char) code;
				s += 4;
				continue;
			}
			n = utf8_decode(s, &c);
			if (n == 0)
			{
				file_error(path, line_number, "bad UTF-8 in", key);
				break;
			}
			if (!put_font_char(c, phrase->text, &out_length))
			{
				char detail[MAX_KEY_LEN + 32];
				snprintf(detail, sizeof(detail), "U+%04X in %s", c, key);
				file_error(path, line_number, "the game font has no character", detail);
			}
			s += n;
		}
		phrase->text[out_length] = '\0';
	}
	fclose(input);
	return 0;
}

// --- Actions ------------------------------------------------------------------

static int to_lan(void)
{
	struct PhraseList master, translation;
	int is_translation = base_path[0] != '\0';

	if (read_language(is_translation ? base_path : input_path, &master, 1) < 0)
		return EC_NOFILE;
	if (is_translation && read_language(input_path, &translation, 0) < 0)
		return EC_NOFILE;
	if (error_count)
		return EC_BADINPUT;

	int missing = 0;
	if (is_translation)
	{
		for (int i = 0; i < translation.count; ++i)
		{
			struct Phrase *phrase = &translation.phrases[i];
			if (!find_phrase(&master, phrase->key))
				file_error(input_path, phrase->line, "key not in the master file:", phrase->key);
		}
	}

	FILE *output = fopen(output_path, "wb");
	if (!output)
	{
		printf("ERROR:  Cannot write %s\n", output_path);
		return EC_NOFILE;
	}
	unsigned char buff[4];
	write_big_endian(buff, master.count);
	fwrite(buff, 1, 4, output);
	unsigned int offset = 4 + master.count * 4;
	for (int i = 0; i < master.count; ++i)
	{
		struct Phrase *phrase = &master.phrases[i];
		struct Phrase *text = phrase;
		if (is_translation)
		{
			struct Phrase *translated = find_phrase(&translation, phrase->key);
			if (translated)
				text = translated;
			else if (phrase->text[0] && strncmp(phrase->key, "UNUSED_", 7))
				++missing;
		}
		if (phrase->max_length && font_length(text->text) > phrase->max_length)
		{
			char detail[MAX_TEXT + MAX_KEY_LEN + 64];
			snprintf(detail, sizeof(detail), "%s is %d characters, at most %d fit: \"%s\"",
				phrase->key, font_length(text->text), phrase->max_length, text->source);
			file_error(text == phrase ? (is_translation ? base_path : input_path) : input_path,
				text->line, "too long:", detail);
		}
		write_big_endian(buff, offset);
		fwrite(buff, 1, 4, output);
		offset += font_length(text->text) + 1;
	}
	for (int i = 0; i < master.count; ++i)
	{
		struct Phrase *text = &master.phrases[i];
		if (is_translation)
		{
			struct Phrase *translated = find_phrase(&translation, text->key);
			if (translated)
				text = translated;
		}
		fwrite(text->text, 1, font_length(text->text) + 1, output);
	}
	fclose(output);

	printf("%s: %d phrases", output_path, master.count);
	if (is_translation)
		printf(", %d untranslated (English used)", missing);
	printf("\n");
	if (error_count)
	{
		remove(output_path);
		return EC_BADINPUT;
	}
	return EC_NONE;
}

static int defines(void)
{
	struct PhraseList master;

	if (read_language(input_path, &master, 1) < 0)
		return EC_NOFILE;
	if (error_count)
		return EC_BADINPUT;

	FILE *output = fopen(output_path, "wb");
	if (!output)
	{
		printf("ERROR:  Cannot write %s\n", output_path);
		return EC_NOFILE;
	}
	fprintf(output, "\n// Phrase numbers for Language() and StringLanguage(), generated by slc from\n"
		"// language/ENGLISH.txt.\n");
	for (int i = 0; i < master.count; ++i)
	{
		if (strncmp(master.phrases[i].key, "UNUSED_", 7))
			fprintf(output, "#define LANG_%s %d\n", master.phrases[i].key, i + 1);
	}
	fclose(output);
	printf("%s: %d phrase numbers\n", output_path, master.count);
	return EC_NONE;
}

// Dumps a .LAN file, one phrase per line, in font codes (for inspection).
static int to_txt(void)
{
	FILE *input = fopen(input_path, "rb");
	if (!input)
	{
		printf("ERROR:  Cannot open %s\n", input_path);
		return EC_NOFILE;
	}
	unsigned char buff[4];
	if (fread(buff, 1, 4, input) != 4)
	{
		fclose(input);
		return EC_BADINPUT;
	}
	unsigned int lines_num = read_big_endian(buff);
	fseek(input, lines_num * 4 + 4, SEEK_SET);
	printf("Number of lines: %u\n", lines_num);

	FILE *output = fopen(output_path, "wb");
	if (!output)
	{
		fclose(input);
		return EC_NOFILE;
	}
	int data;
	while (data = fgetc(input), data != EOF)
		fputc(data ? data : '\n', output);
	fclose(output);
	fclose(input);
	return EC_NONE;
}

// --- Books ---------------------------------------------------------------------
//
// A book (language/books/<LANGUAGE>/<NAME>.txt) is a list of pages, each starting
// with a line "=== ..." and holding up to 15 lines of up to 25 cells.  Lines before
// the first page are comments.  The book font (=BOOKFNT.PCX) has ASCII, box pieces
// and picture tiles; each translation's book font (=BOOK<n>.PCX) adds its accented
// letters in the codes no book uses, as language/books/FONTS.txt lists them.

#define BOOK_W		(25)
#define BOOK_H		(15)
#define BOOK_MAX_PAGES	(64)
#define BOOK_SLOTS	(16)

static const unsigned char book_slot_codes[BOOK_SLOTS] = {
	0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
	0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1F, 0x8C
};

static const struct { unsigned int code_point; unsigned char code; } book_boxes[] = {
	{ 0x250C, 0xCD }, { 0x2594, 0xCE }, { 0x2510, 0xCF },	// top: corner, line, corner
	{ 0x251C, 0xDD }, { 0x2500, 0xDE }, { 0x2524, 0xDF },	// middle: tee, line, tee
	{ 0x258F, 0xED }, { 0x2506, 0xEE }, { 0x2595, 0xEF },	// left side, dotted bar, right side
	{ 0x2514, 0xFD }, { 0x2581, 0xFE }, { 0x2518, 0xFF },	// bottom: corner, line, corner
};

// The letters of a translation's book font, in slot order (from FONTS.txt).
static unsigned int book_letters[BOOK_SLOTS];
static int book_letter_count = 0;

static int read_book_fonts(void)
{
	FILE *input = fopen(fonts_path, "rb");
	if (!input)
	{
		printf("ERROR:  Cannot open %s\n", fonts_path);
		return -1;
	}
	char line[1024];
	int line_number = 0, found = 0;
	while (fgets(line, sizeof(line), input))
	{
		++line_number;
		char name[MAX_KEY_LEN];
		int number, used;
		if (line[0] == '#' || sscanf(line, "%63s %d %n", name, &number, &used) < 2)
			continue;
		if (strcmp(name, language_name))
			continue;
		found = 1;
		const unsigned char *s = (const unsigned char *) line + used;
		while (*s && *s != '\n' && *s != '\r')
		{
			unsigned int c;
			int n = utf8_decode(s, &c);
			if (!n)
			{
				file_error(fonts_path, line_number, "not UTF-8", NULL);
				break;
			}
			s += n;
			if (c == ' ')
				continue;
			if (book_letter_count == BOOK_SLOTS)
			{
				file_error(fonts_path, line_number, "too many letters; the book font has room for 16", NULL);
				break;
			}
			book_letters[book_letter_count++] = c;
		}
	}
	fclose(input);
	if (!found)
		printf("ERROR:  %s has no line for %s\n", fonts_path, language_name);
	return found && !error_count ? 0 : -1;
}

// Appends the book font codes for one character; returns 0 if the book font can't show it.
static int put_book_char(unsigned int c, unsigned char *out, int *length)
{
	if (c >= 32 && c < 127)
	{
		out[(*length)++] = (unsigned char) c;
		return 1;
	}
	if (c >= 0x2800 && c <= 0x28FF)		// braille: a raw code (picture tiles)
	{
		out[(*length)++] = (unsigned char) (c - 0x2800);
		return 1;
	}
	for (size_t i = 0; i < sizeof(book_boxes) / sizeof(book_boxes[0]); ++i)
	{
		if (book_boxes[i].code_point == c)
		{
			out[(*length)++] = book_boxes[i].code;
			return 1;
		}
	}
	for (int i = 0; i < book_letter_count; ++i)
	{
		if (book_letters[i] == c)
		{
			out[(*length)++] = book_slot_codes[i];
			return 1;
		}
	}
	// A plain form, for letters this book font lacks: É as E, quotes, ...  Only
	// for capitals and punctuation, so a lowercase letter missing from FONTS.txt
	// is an error rather than losing its accent.
	const struct FontChar *fc = find_font_char(c);
	if (!fc || (fc->plain[0] >= 'a' && fc->plain[0] <= 'z' && strcmp(fc->plain, "oe")))
		return 0;
	for (const char *p = fc->plain; *p && *length < MAX_TEXT - 1; ++p)
		out[(*length)++] = (unsigned char) *p;
	return 1;
}

static int book(void)
{
	if (language_name[0] && strcmp(language_name, "ENGLISH") && read_book_fonts())
		return EC_BADINPUT;
	FILE *input = fopen(input_path, "rb");
	if (!input)
	{
		printf("ERROR:  Cannot open %s\n", input_path);
		return EC_NOFILE;
	}
	static unsigned char pages[BOOK_MAX_PAGES][BOOK_H][BOOK_W];
	memset(pages, ' ', sizeof(pages));
	int page = -1, row = 0, line_number = 0;
	char line[4096];
	while (fgets(line, sizeof(line), input))
	{
		++line_number;
		size_t len = strlen(line);
		while (len && (line[len - 1] == '\n' || line[len - 1] == '\r'))
			line[--len] = 0;
		if (!strncmp(line, "===", 3))
		{
			if (++page == BOOK_MAX_PAGES)
			{
				file_error(input_path, line_number, "too many pages", NULL);
				break;
			}
			row = 0;
			continue;
		}
		if (page < 0)
			continue;			// comments before the first page
		if (row == BOOK_H)
		{
			if (len)
				file_error(input_path, line_number, "a page has 15 lines at most", NULL);
			continue;
		}
		unsigned char cells[MAX_TEXT];
		int count = 0;
		const unsigned char *s = (const unsigned char *) line;
		while (*s)
		{
			unsigned int c;
			int n = utf8_decode(s, &c);
			if (!n)
			{
				file_error(input_path, line_number, "not UTF-8", NULL);
				break;
			}
			if (!put_book_char(c, cells, &count))
			{
				char detail[64];
				snprintf(detail, sizeof(detail), "U+%04X (%.*s)", c, n, (const char *) s);
				file_error(input_path, line_number, "the book font has no", detail);
			}
			s += n;
		}
		if (count > BOOK_W)
		{
			char detail[64];
			snprintf(detail, sizeof(detail), "%d cells, at most %d fit", count, BOOK_W);
			file_error(input_path, line_number, "too long:", detail);
			count = BOOK_W;
		}
		memcpy(pages[page][row], cells, count);
		++row;
	}
	fclose(input);
	if (page < 0)
		printf("ERROR:  %s has no pages\n", input_path);
	if (error_count || page < 0)
		return EC_BADINPUT;

	FILE *output = fopen(output_path, "wb");
	if (!output)
	{
		printf("ERROR:  Cannot write %s\n", output_path);
		return EC_NOFILE;
	}
	size_t size = (size_t) (page + 1) * BOOK_H * BOOK_W;
	int ok = fwrite(pages, 1, size, output) == size;
	ok = !fclose(output) && ok;
	if (!ok)
	{
		remove(output_path);
		return EC_NOFILE;
	}
	printf("%s: %d pages\n", output_path, page + 1);
	return EC_NONE;
}

static void help(void)
{
	printf("Quick help:\n"
		"  -h                    help\n"
		"  --to-lan <txt_file>   converts a language file to LAN\n"
		"  --base <txt_file>     the master (English) file, when converting a translation\n"
		"  --defines <txt_file>  writes LANG_<KEY> phrase numbers for DEFINE.TXT\n"
		"  --to-txt <lan_file>   dumps a LAN file, one phrase per line (font codes)\n"
		"  --book <txt_file>     converts a book (pages of 25x15 cells) to its DAT file\n"
		"  --language <NAME>     the book's language (default ENGLISH)\n"
		"  --fonts <txt_file>    the book font letters of the translations (FONTS.txt)\n"
		"  -o <file>             specifies the output file\n");
}

static const char *basename_of(const char *path)
{
	const char *base = strrchr(path, '/');
	return base ? base + 1 : path;
}

int main(int argc, char *argv[])
{
	printf("SoulFu LANguage converter\n\n");

	for (int i = 1; i < argc; ++i)
	{
		enum Action new_action = A_NONE;
		char *target = NULL;

		if (!strcmp(argv[i], "-h"))
			new_action = A_HELP;
		else if (!strcmp(argv[i], "--to-txt"))
			new_action = A_TO_TXT, target = input_path;
		else if (!strcmp(argv[i], "--to-lan"))
			new_action = A_TO_LAN, target = input_path;
		else if (!strcmp(argv[i], "--defines"))
			new_action = A_DEFINES, target = input_path;
		else if (!strcmp(argv[i], "--book"))
			new_action = A_BOOK, target = input_path;
		else if (!strcmp(argv[i], "--fonts"))
			target = fonts_path;
		else if (!strcmp(argv[i], "--language"))
		{
			if (i + 1 >= argc || strlen(argv[i + 1]) >= sizeof(language_name))
			{
				printf("Error: bad arguments.\n");
				return EC_BADARGS;
			}
			strcpy(language_name, argv[++i]);
		}
		else if (!strcmp(argv[i], "--base"))
			target = base_path;
		else if (!strcmp(argv[i], "-o"))
			target = output_path;
		else
		{
			printf("Error: unknown argument %s\n", argv[i]);
			return EC_BADARGS;
		}

		if (new_action != A_NONE)
		{
			if (action != A_NONE)
			{
				printf("Error: more than one action.\n");
				return EC_BADARGS;
			}
			action = new_action;
		}
		if (target)
		{
			if (i + 1 >= argc || strlen(argv[i + 1]) >= PATH_LEN)
			{
				printf("Error: bad arguments.\n");
				return EC_BADARGS;
			}
			strcpy(target, argv[++i]);
		}
	}

	if (output_path[0] == '\0' && (action == A_TO_TXT || action == A_TO_LAN))
	{
		const char *base = basename_of(input_path);
		if (strlen(base) + 5 > sizeof(output_path))
		{
			printf("Error: bad arguments.\n");
			return EC_BADARGS;
		}
		strcpy(output_path, base);
		strcat(output_path, action == A_TO_TXT ? ".TXT" : ".LAN");
	}
	if (output_path[0] == '\0' && action == A_DEFINES)
		strcpy(output_path, "LANGDEFS.TXT");

	switch (action)
	{
		case A_HELP:
			help();
			return EC_NONE;
		case A_TO_TXT:
			return to_txt();
		case A_TO_LAN:
			return to_lan();
		case A_DEFINES:
			return defines();
		case A_BOOK:
			if (output_path[0] == '\0')
			{
				printf("Error: --book needs -o.\n");
				return EC_BADARGS;
			}
			return book();
		case A_NONE:
		default:
			printf("Error: no action provided.\n");
			printf("Type %s -h to get a quick help.\n", argv[0]);
			return EC_NOACTION;
	}
}
