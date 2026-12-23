// logfile.h - what other files use from logfile.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_LOGFILE_H
#define SOULFU_LOGFILE_H

extern int log_error_count;
void log_message(char *format, ...);
signed char open_logfile(void);

#endif
