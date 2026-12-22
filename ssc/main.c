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
static int error_count = 0;

static void help(void);
static int compile(void);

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
	}

	switch (action)
	{
		case A_HELP:
			help();
			return EC_NONE;
		case A_COMPILE:
			return compile();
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

static int compile(void)
{
	if ('\0' == output_path[0])
		strcpy(output_path, input_path);
	printf("Input path: %s\n", input_path);
	printf("Output path: %s\n", output_path);

	struct src_host host = { host_log, host_find_run };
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
			printf("ERROR:  Could not write %s\n", path);
			++error_count;
		}
	}
	printf("Compilerizing done.\n");

	return error_count ? EC_COMPILE : EC_NONE;
}
