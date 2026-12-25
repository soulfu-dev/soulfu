// message.h - what other files use from message.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_MESSAGE_H
#define SOULFU_MESSAGE_H

#define MESSAGE_MAX 16                  // Maximum number of messages
#define MAX_MESSAGE_SIZE 128            // Maximum length of the messages
extern unsigned char message_read;
extern char message_buffer[MESSAGE_MAX][MAX_MESSAGE_SIZE];
extern unsigned char* sanitize_file;
extern unsigned short message_size;
#define message_get(VAL) message_buffer[(message_read-VAL) & (MESSAGE_MAX-1)]
void message_reset(void);
void message_setup(void);

#endif
