// ssc - the SoulFu script compiler.
//
// Compiles every .SRC file of a directory into a .RUN file with the shared
// script compiler in script/, the same code the game uses for its development
// tools. All scripts are kept in memory while compiling, because compiling one
// script reads the headers of the scripts it calls.

#include <ctype.h>
#include <dirent.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>

#include "src_compiler.h"

#define DEFAULT_SDF_DIR		"sfd"
#define PATH_LEN			(1024)
#define NAME_LEN			(16)

enum ErrCode
{
	EC_NONE,
	EC_NOACTION,
	EC_NODIR,
	EC_BADARGS,
	EC_COMPILE
};

enum Action
{
	A_NONE,
	A_HELP,
	A_COMPILE,
};

struct Script
{
	char name[NAME_LEN];		// file name without extension, like "WSTATUS"
	unsigned char *src;
	unsigned int src_size;
	unsigned char *run;			// header after headerizing, compiled file after compilerizing
	unsigned int run_size;
};

static char input_path[PATH_LEN] = DEFAULT_SDF_DIR;
static char output_path[PATH_LEN] = "";
static struct Script *scripts = NULL;
static int script_count = 0;
static char (*data_files)[PATH_LEN] = NULL;	// every file of the input directory, for FILE: strings
static int data_file_count = 0;
static int error_count = 0;
static int force = 0;

static void help(void);
static int compile(const char *program);

int main(int argc, char *argv[])
{
	enum Action action = A_NONE;

	printf("SoulFu script compiler\n\n");

	for (int i = 1; i < argc; ++i)
	{
		if (!strcmp(argv[i], "-h"))
		{
			action = A_HELP;
		}
		else if (!strcmp(argv[i], "-c"))
		{
			action = A_COMPILE;
		}
		else if (!strcmp(argv[i], "-i") || !strcmp(argv[i], "-o"))
		{
			if ((i + 1) >= argc || strlen(argv[i + 1]) >= PATH_LEN)
			{
				printf("Error: bad arguments.\n");
				return EC_BADARGS;
			}
			strcpy(argv[i][1] == 'i' ? input_path : output_path, argv[i + 1]);
			++i;
		}
		else if (!strcmp(argv[i], "-f"))
		{
			force = 1;
		}
	}

	switch (action)
	{
		case A_HELP:
			help();
			return EC_NONE;
		case A_COMPILE:
			return compile(argv[0]);
		case A_NONE:
		default:
			printf("Error: no action provided.\n");
			printf("Type %s -h to get a quick help.\n", argv[0]);
			return EC_NOACTION;
	}
}

static void help(void)
{
	printf("Quick help:\n"
		"  -h           help\n"
		"  -c           compile\n"
		"  -f           force recompilation of all scripts\n"
		"  -i <path>    specifies input path\n"
		"  -o <path>    specifies output path\n");
}

// Reads a whole file into memory; returns NULL if it can't.
static unsigned char *read_file(const char *path, unsigned int *size)
{
	FILE *input = fopen(path, "rb");
	if (!input)
		return NULL;
	fseek(input, 0, SEEK_END);
	long length = ftell(input);
	fseek(input, 0, SEEK_SET);
	unsigned char *data = malloc(length > 0 ? length : 1);
	if (data && fread(data, 1, length, input) != (size_t) length)
	{
		free(data);
		data = NULL;
	}
	fclose(input);
	*size = (unsigned int) length;
	return data;
}

static int write_file(const char *path, const unsigned char *data, unsigned int size)
{
	FILE *output = fopen(path, "wb");
	if (!output)
		return -1;
	int ok = fwrite(data, 1, size, output) == size;
	return (fclose(output) == 0 && ok) ? 0 : -1;
}

static int names_equal(const char *a, const char *b)
{
	while (*a && toupper((unsigned char) *a) == toupper((unsigned char) *b))
	{
		++a;
		++b;
	}
	return toupper((unsigned char) *a) == toupper((unsigned char) *b);
}

static void host_log(const char *line)
{
	printf("%s\n", line);
	if (!strncmp(line, "ERROR", 5))
		++error_count;
}

static unsigned char *host_find_run(const char *name, unsigned int *size)
{
	for (int i = 0; i < script_count; ++i)
	{
		if (scripts[i].run && names_equal(scripts[i].name, name))
		{
			*size = scripts[i].run_size;
			return scripts[i].run;
		}
	}
	return NULL;
}

static int find_data_file(const char *name)
{
	for (int i = 0; i < data_file_count; ++i)
	{
		if (names_equal(data_files[i], name))
			return i;
	}
	return -1;
}

// The game decompresses some files when it loads the datafile, before it links the
// scripts, and the scripts refer to the results: NAME.RGB comes from NAME.JPG or
// NAME.PCX, NAME.RAW from NAME.OGG and NAME.RDY from NAME.DDD.
static const char *const decoded_from[][3] = {
	{ ".RGB", ".JPG", ".PCX" },
	{ ".RAW", ".OGG", NULL },
	{ ".RDY", ".DDD", NULL },
};

static int host_file_number(const char *name)
{
	int found = find_data_file(name);
	if (found >= 0)
		return found;

	const char *dot = strrchr(name, '.');
	for (size_t d = 0; dot && d < sizeof(decoded_from) / sizeof(decoded_from[0]); ++d)
	{
		if (!names_equal(dot, decoded_from[d][0]))
			continue;
		for (int k = 1; k < 3 && decoded_from[d][k]; ++k)
		{
			char source[PATH_LEN];
			snprintf(source, sizeof(source), "%.*s%s", (int)(dot - name), name, decoded_from[d][k]);
			found = find_data_file(source);
			if (found >= 0)
				return found;
		}
	}
	// The RUN files are written to the output directory, which may be another one.
	// (dot was found above)
	if (dot && names_equal(dot, ".RUN") && (size_t)(dot - name) < NAME_LEN)
	{
		char script_name[NAME_LEN] = "";
		memcpy(script_name, name, dot - name);
		for (int i = 0; i < script_count; ++i)
		{
			if (names_equal(scripts[i].name, script_name))
				return data_file_count + i;
		}
	}
	return -1;
}

static int host_run_file_number(const unsigned char *run_data)
{
	for (int i = 0; i < script_count; ++i)
	{
		if (scripts[i].run == run_data)
			return data_file_count + i;
	}
	return 65535;
}

static unsigned char *copy_of(const unsigned char *data, unsigned int size)
{
	unsigned char *copy = malloc(size ? size : 1);
	if (copy)
		memcpy(copy, data, size);
	return copy;
}

static int compare_scripts(const void *a, const void *b)
{
	return strcmp(((const struct Script *) a)->name, ((const struct Script *) b)->name);
}

// Loads every .SRC file of the input directory, in name order.
static int load_scripts(void)
{
	DIR *dirp = opendir(input_path);
	if (NULL == dirp)
		return -1;

	struct dirent *entry;
	while ((entry = readdir(dirp)))
	{
		const char *dot = strrchr(entry->d_name, '.');
		if (!dot || strcmp(dot, ".SRC") || (size_t)(dot - entry->d_name) >= NAME_LEN)
			continue;

		scripts = realloc(scripts, (script_count + 1) * sizeof(struct Script));
		struct Script *script = &scripts[script_count];
		memset(script, 0, sizeof(*script));
		memcpy(script->name, entry->d_name, dot - entry->d_name);

		char path[PATH_LEN * 2];
		snprintf(path, sizeof(path), "%s/%s", input_path, entry->d_name);
		script->src = read_file(path, &script->src_size);
		if (!script->src)
		{
			printf("ERROR:  Could not read %s\n", path);
			++error_count;
			continue;
		}
		++script_count;
	}
	closedir(dirp);
	qsort(scripts, script_count, sizeof(struct Script), compare_scripts);
	return 0;
}

// Lists every file of the input directory, for the link check.
static int list_data_files(void)
{
	DIR *dirp = opendir(input_path);
	if (NULL == dirp)
		return -1;

	struct dirent *entry;
	while ((entry = readdir(dirp)))
	{
		if (entry->d_name[0] == '.' || strlen(entry->d_name) >= PATH_LEN)
			continue;
		data_files = realloc(data_files, (data_file_count + 1) * sizeof(*data_files));
		strcpy(data_files[data_file_count++], entry->d_name);
	}
	closedir(dirp);
	return 0;
}

// Links every compiled script the way the game does at startup, and fails on anything
// the game would only shrug at: calls to functions that don't exist, and FILE: strings
// naming files that don't exist.  The linking works on the copies in memory; the RUN
// files written are unlinked, as the game expects.
static void link_check(void)
{
	struct src_link_problems problems = { 0, 0, 0 };

	printf("Checking links...\n");
	if (list_data_files() < 0)
	{
		printf("ERROR:  Could not list %s\n", input_path);
		++error_count;
		return;
	}
	for (int i = 0; i < script_count; ++i)
	{
		if (!src_functionize(scripts[i].run, scripts[i].run_size, scripts[i].name, &problems))
			printf("ERROR:  Linking failed for %s.RUN\n", scripts[i].name);
	}
	printf("Link check: %d missing functions, %d missing RUN files, %d missing files.\n",
		problems.missing_functions, problems.missing_run_files, problems.missing_files);
}

static int up_to_date(const char *program)
{
	if (script_count == 0)
		return 0;

	char path[PATH_LEN * 2];
	struct stat info;

	snprintf(path, sizeof(path), "%s/DEFINE.TXT", input_path);
	if (stat(path, &info) != 0)
		return 0;
	time_t newest = info.st_mtime;

	if (stat(program, &info) != 0)
		return 0;
	if (info.st_mtime > newest)
		newest = info.st_mtime;

	for (int i = 0; i < script_count; ++i)
	{
		snprintf(path, sizeof(path), "%s/%s.SRC", input_path, scripts[i].name);
		if (stat(path, &info) != 0)
			return 0;
		if (info.st_mtime > newest)
			newest = info.st_mtime;
	}
	for (int i = 0; i < script_count; ++i)
	{
		snprintf(path, sizeof(path), "%s/%s.RUN", output_path, scripts[i].name);
		if (stat(path, &info) != 0 || info.st_size <= 0 || info.st_mtime <= newest)
			return 0;
	}
	return 1;
}

static int load_runs(void)
{
	char path[PATH_LEN * 2];

	for (int i = 0; i < script_count; ++i)
	{
		snprintf(path, sizeof(path), "%s/%s.RUN", output_path, scripts[i].name);
		scripts[i].run = read_file(path, &scripts[i].run_size);
		if (!scripts[i].run)
		{
			while (i-- > 0)
			{
				free(scripts[i].run);
				scripts[i].run = NULL;
				scripts[i].run_size = 0;
			}
			return 0;
		}
	}
	return 1;
}

static int compile(const char *program)
{
	if ('\0' == output_path[0])
		strcpy(output_path, input_path);
	printf("Input path: %s\n", input_path);
	printf("Output path: %s\n", output_path);

	struct src_host host = { host_log, host_find_run, host_file_number, host_run_file_number };
	src_set_host(&host);

	char path[PATH_LEN * 2];
	unsigned int define_size;
	snprintf(path, sizeof(path), "%s/DEFINE.TXT", input_path);
	unsigned char *define_text = read_file(path, &define_size);
	if (!src_define_setup(define_text, define_size))
		return EC_COMPILE;

	if (load_scripts() < 0)
	{
		printf("Error: data directory not found.\n");
		return EC_NODIR;
	}

#ifdef __MINGW32__
	mkdir(output_path);
#else
	mkdir(output_path, 0755);
#endif

	if (!error_count && !force && up_to_date(program) && load_runs())
	{
		printf("Scripts up to date.\n");
		link_check();
		return error_count ? EC_COMPILE : EC_NONE;
	}

	printf("Headerizing %d scripts...\n", script_count);
	for (int i = 0; i < script_count; ++i)
	{
		const unsigned char *run;
		unsigned int run_size;
		if (src_headerize(scripts[i].src, scripts[i].src_size, scripts[i].name, &run, &run_size))
		{
			scripts[i].run = copy_of(run, run_size);
			scripts[i].run_size = run_size;
		}
		else
		{
			printf("ERROR:  Headerizing failed for %s.SRC\n", scripts[i].name);
			++error_count;
		}
	}
	if (error_count)
		return EC_COMPILE;

	printf("Compilerizing...\n");
	for (int i = 0; i < script_count; ++i)
	{
		const unsigned char *run;
		unsigned int run_size;
		if (!src_compilerize(scripts[i].src, scripts[i].src_size, scripts[i].name, &run, &run_size))
		{
			printf("ERROR:  Compilerizing failed for %s.SRC\n", scripts[i].name);
			++error_count;
			continue;
		}

		// Later scripts look up this one's functions in its compiled data, as in the game.
		free(scripts[i].run);
		scripts[i].run = copy_of(run, run_size);
		scripts[i].run_size = run_size;

		snprintf(path, sizeof(path), "%s/%s.RUN", output_path, scripts[i].name);
		if (write_file(path, run, run_size) < 0)
		{
			remove(path);
			printf("ERROR:  Could not write %s\n", path);
			++error_count;
		}
	}
	printf("Compilerizing done.\n");

	if (!error_count)
		link_check();

	return error_count ? EC_COMPILE : EC_NONE;
}
