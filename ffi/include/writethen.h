/* C interface to WriteThen's core (ffi/src holds the documentation). */
#ifndef WRITETHEN_H
#define WRITETHEN_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* QuickDraw's style bits, as the measuring functions get them. */
enum {
    WT_BOLD = 1,
    WT_ITALIC = 2,
    WT_UNDERLINE = 4,
    WT_OUTLINE = 8,
    WT_SHADOW = 16,
    WT_CONDENSE = 32,
    WT_EXTEND = 64,
};

/* How wide and high the shell's fonts are. A session asks for each once, and keeps the answer. */
typedef struct WtMetrics {
    void *context;
    /* The width of one character (a Unicode scalar value) as it is drawn, in points. With Page Setup's
       Fractional Widths on text is laid out so; off, in the six ordinary fonts of WriteNow's time, its
       characters stand further apart or closer together, and the view and the pages say by how much. */
    double (*advance)(void *context, const char *font, uint16_t size, uint8_t style, uint32_t c);
    /* How far the font reaches above and below the baseline, in points. It is not asked for the nine fonts of
       WriteNow's time, whose lines are as high as they were there. */
    void (*vertical)(void *context, const char *font, uint16_t size, uint8_t style,
                     double *ascent, double *descent);
    /* The width, as it is drawn, of what a reader sees as one character though it is several: a
       letter with an accent of its own, an emoji of five. NULL: advance's of all of them. */
    double (*cluster_advance)(void *context, const char *font, uint16_t size, uint8_t style,
                              const char *text);
} WtMetrics;

/* The language of WriteThen's own texts, the same for every session: wt_set_language takes a code as the
   system gives it ("nl", "nl-BE"; English where there is no table of it), and whether to use a Mac's words where
   others have their own. wt_languages_json: [{"code":"en","name":"English"},{"code":"nl","name":"Nederlands"},…].
   wt_say: what an English text is in it, NULL for the same; a text with a name or a number filled in is known by the
   words round it; `context` is for a word with more than one meaning (i18n/README.md), "" for none. The core uses it
   itself for the names of WriteNow's own styles, a style's definition, the colours' names, dates and times, what a
   merge says and what a screen reader is given; the other texts here are in English. Free with wt_string_free. */
void wt_set_language(const char *code, bool mac);
char *wt_languages_json(void);
char *wt_say(const char *text, const char *context);

/* What was typed in a field for a number, NaN if that is something else: a comma is the decimal sign as a full
   stop is, whatever the language, so that "2,5" is never 25. */
double wt_typed_number(const char *text);

typedef struct WtSession WtSession;

WtSession *wt_session_new(WtMetrics metrics);
/* The same for a region, a country's two letters as in "NL": on its paper, with margins of an inch or
   2.5 cm. NULL is WriteNow's: US Letter. wt_region_has_centimetres: what the ruler has there until the
   user chooses. */
WtSession *wt_session_new_for(const char *region, WtMetrics metrics);
bool wt_region_has_centimetres(const char *region);
/* NULL if the bytes are not a WriteNow or MacWrite document. wt_is_older: whether they are one of
   WriteNow 2.2 or older, or of MacWrite, which opens as a new document that nobody has saved yet
   (spec/file-format-2.md, spec/macwrite.md). */
WtSession *wt_session_open(const uint8_t *data, size_t len, WtMetrics metrics);
bool wt_is_older(const uint8_t *data, size_t len);
/* What to say of a file that none of these can read, as a JSON list of what it is and what to do ("" for
   nothing); NULL if it holds nothing but text. to: 0 it was to be opened, 1 to go into the text, 2
   something else. Free it with wt_string_free. */
char *wt_told_of_file(const char *name, const uint8_t *data, size_t len, uint8_t to);
/* The text of a text file as UTF-8, whether it was written so, as UTF-16, or with a byte for each character
   as Windows or the Macintosh had them; NULL if it holds anything else. Free it with wt_string_free. */
char *wt_text_of_file(const uint8_t *data, size_t len);
/* A new document after the default one, from wt_default_document's bytes; NULL as above. */
WtSession *wt_session_new_from(const uint8_t *data, size_t len, WtMetrics metrics);
/* A text file, as UTF-8. Each line is a paragraph; with line_breaks not 0 its lines were broken by
   hand, and only an empty line parts paragraphs. WriteNow asks which it is; wt_line_breaks_json looks
   whether the text tells: "byHand" true or false, or null and then "likely" for the likelier, with
   "samples" of a few lines as the paragraphs of either. The document is as a new
   one for the region; wt_session_open_text_like has it as one after the default document, from
   wt_default_document's bytes, without that one's words; NULL if they cannot be read. */
WtSession *wt_session_open_text(const char *text, int32_t line_breaks, const char *region, WtMetrics metrics);
char *wt_line_breaks_json(const char *text);
WtSession *wt_session_open_text_like(const uint8_t *data, size_t len, const char *text, int32_t line_breaks,
                                     WtMetrics metrics);

/* A text with its formats that another program made: RTF, a file or from the clipboard (spec/import.md), or
   Word's .docx (docs/docx.md). wt_rich_new: NULL if it is neither, or cannot be read. wt_rich_image gives the
   PNG, JPEG and other pictures in it that the shell is to decode, from 0 until NULL; it gives the pixels of
   each back with wt_rich_set_image, as for wt_insert_image, before it uses the text. The bytes stay the
   text's, and pictures the shell cannot read are left out.
   wt_rich_open opens it as a new document that nobody has saved yet; wt_own_docx, called next, tells that the
   .docx is the document's own file instead, in which it will be saved. wt_rich_insert is File ▸ Insert
   Document/Graphic…, and after either wt_rich_said tells what the user is to know of what is not there (NULL:
   nothing; wt_string_free). wt_rich_set_clipboard gives RTF to Paste; its text is the same without formats, or
   NULL, and tells whether the last paragraph was copied whole. */
typedef struct WtRichText WtRichText;
WtRichText *wt_rich_new(const uint8_t *data, size_t len);
const uint8_t *wt_rich_image(const WtRichText *rich, size_t index, size_t *len);
void wt_rich_set_image(WtRichText *rich, size_t index, const uint8_t *rgba, uint32_t width, uint32_t height);
WtSession *wt_rich_open(WtRichText *rich, WtMetrics metrics);
void wt_own_docx(WtSession *session);
void wt_rich_insert(WtRichText *rich, WtSession *session);
char *wt_rich_said(const WtRichText *rich);
void wt_rich_set_clipboard(const WtRichText *rich, WtSession *session, const char *text);
void wt_rich_free(WtRichText *rich);
void wt_session_free(WtSession *session);

void wt_type(WtSession *session, const char *text);
/* The Tab key is held from now on (after "Tab" through wt_key), or with 0 it is let go or the window
   loses the keyboard. The first character typed while it is held fills that tab's room, a leader, and
   each further one that of a tab more. */
void wt_hold_tab(WtSession *session, int32_t held);
/* A dialog opens, or another window comes in front: what is typed after it is another step for Undo.
   wt_saved does the same. */
void wt_end_typing(WtSession *session);
/* Key names as the lab harness logs them: "Left", "shift+Right", "alt+z" (alt = Command,
   super = Option). 0, or -1 for a key the core does not know.
   What today's keys do and WriteNow's do not has names of the core's own, which work in both habits
   (wt_set_habits); a shell gives them for its system's keys:
     name                    goes to                                                 Mac            Windows, Linux
     "alt+Left"              the line's start (WriteNow's own)                       Cmd-Left       Home
     "alt+Right"             the line's end (WriteNow's own)                         Cmd-Right      End
     "word-left"             the word's start, or that of the one before             Opt-Left       Ctrl-Left
     "word-right"            the word's end, or that of the next one                 Opt-Right
     "word-next"             the next word's start, or the paragraph's end                          Ctrl-Right
     "paragraph-start"       the paragraph's start, or that of the one before        Opt-Up         Ctrl-Up
     "paragraph-end"         the paragraph's end, or that of the next one            Opt-Down
     "paragraph-next"        the next paragraph's start                                             Ctrl-Down
     "this-paragraph-start"  the paragraph's start, and stays there                  Ctrl-A
     "this-paragraph-end"    the paragraph's end, and stays there                    Ctrl-E
     "page-up"               a window's height up, and the window with it            Opt-Page Up    Page Up
     "page-down"             the same down                                           Opt-Page Down  Page Down
     "document-start"        the start of the main text, or of all headers or notes  Cmd-Up         Ctrl-Home
     "document-end"          its end                                                 Cmd-Down       Ctrl-End
   With "shift+" before the name they select up to there. In a table's cell those by words and paragraphs go
   on into the next cell, and out of the table, as the arrows do; with "shift+document-start", "-end",
   "shift+page-up" and "-down" a selection made in a cell ends with it. In the views of headers, footers and
   notes they go on into the next one. These delete:
     "delete-word-left"      back to where "word-left" goes                          Opt-Delete     Ctrl-Backspace
     "delete-word-right"     on to where "word-right" goes                           Opt-Fn-Delete
     "delete-word-next"      on to where "word-next" goes                                           Ctrl-Delete
     "delete-line-start"     back to the line's start                                Cmd-Delete
     "delete-paragraph-end"  on to the paragraph's end; there, the return            Ctrl-K
   With something selected they delete that. "BackSpace" and "Delete" delete a character. "Prior", "Next",
   "Home" and "End" only scroll. */
int32_t wt_key(WtSession *session, const char *key);
/* Points from the paper's left edge and from the top of the view (see wt_view_json). */
void wt_click(WtSession *session, double x, double y, uint8_t count);
/* View > Document View (0), Header/Footer View (1), Footnote View (2). */
void wt_show_view(WtSession *session, int32_t kind);
/* Custom ▸ Paragraph Styles: 0 is New… (the Paragraph Style dialog: its name through wt_type,
   OK as "Return" and Cancel as "alt+period" through wt_key); another number applies that style.
   Custom ▸ Character Styles: -1 is New… (the Character Style dialog, likewise), 0 No Character
   Style, another number applies that style.
   wt_styles_json: {"paragraph":[{"number":1,"name":"Body Style","depth":0,"checked":true},…],
   "character":[{"number":0,"name":"No Character Style","checked":true},…],
   "bar":null or {"paragraph":"…","character":"…"},
   "dialog":null or {"kind":"paragraph" or "character","name":"…","selected":true,
   "editing":false,"number":0,"fixed":false,"affects":null or [11 booleans],"key":0,"next":0,
   "based_on":0,"bases":[1,…],"transparent":false,"marker":false,"definition":["Font = Geneva",…,null,…]},
   "list":null or {"rows":[{"number":1,"name":"Body Style","depth":0} or null,…],"selected":1,
   "deletable":false,"definition":[…]}}:
   the submenus' styles in their order, the window's style pop-ups (null: none shown), the open
   style dialog (its name, "fixed" for WriteNow's own styles, whether it edits a style and which, the Affects boxes, null for a
   paragraph style based on none, "marker" for a footnote style, which has neither key nor base,
   its definition in words) and the open Edit/Delete Style dialog, with the selected
   style's definition (null rows and lines are dotted lines, a line that goes on from the one
   above starts with spaces); free with wt_string_free.
   While a style dialog is open, wt_font, wt_size, wt_style, wt_color and, in the Paragraph
   Style dialog, the wt_ruler functions change the style, and wt_format_json shows it.
   wt_edit_delete_style opens Custom ▸ Edit/Delete Style…; wt_style_list acts in it: 0 selects
   style `number`, 1 Delete, 2 Edit… (the style's own dialog), 3 Cancel; without it 4 opens the
   dialog of style `number` (a style chosen with Option). wt_style_affects
   clicks an Affects box: 0-4 Font, Size, Style, Color, Super/Sub; 5-10 Left Margin, First Line
   Indent, Right Margin, Alignment, Line Spacing, Tabs. */
void wt_paragraph_style(WtSession *session, uint8_t number);
void wt_character_style(WtSession *session, int32_t number);
char *wt_styles_json(WtSession *session);
void wt_edit_delete_style(WtSession *session);
void wt_style_list(WtSession *session, int32_t action, uint8_t number);
void wt_style_affects(WtSession *session, int32_t index);
/* The style dialogs' pop-ups: wt_style_keys_json lists the ⌘ Key items, [{"key":0,"label":
   "None"}, null (a line), {"key":53,"label":"⌘5"}, …], with "taken":true where another style has
   the key, which cannot be chosen then, and in today's habits "from":"Save As" where a style with that
   key takes it from a command; the submenus' styles carry "key" (null
   or {"key":…,"label":…}) and the open dialog "key", "next" (a paragraph style, 0 for This
   Style) and "based_on" (a style, 0 for None; "bases" are those it can be: not the style being
   edited, and none based on it). wt_style_dialog_choose sets them (-1 leaves one as it is);
   wt_style_dialog_name sets the name,
   wt_style_transparent a character style's Opaque or Transparent. wt_add_to_style is
   Custom ▸ Add to Style (⇧⌘Z); wt_style_remove the Paragraph (false) or Character (true)
   Styles submenu's Remove; wt_import_styles Import Styles… from the bytes of a WriteNow, MacWrite or
   Word document or an RTF file (false if unreadable). */
char *wt_style_keys_json(WtSession *session);
void wt_style_dialog_choose(WtSession *session, int32_t key, int32_t next, int32_t base);
void wt_style_dialog_name(WtSession *session, const char *name);
void wt_style_transparent(WtSession *session, bool transparent);
void wt_add_to_style(WtSession *session);
void wt_style_remove(WtSession *session, bool character);
bool wt_import_styles(WtSession *session, const uint8_t *data, size_t len);
void wt_extend(WtSession *session, double x, double y);
void wt_release(WtSession *session);
/* A picture dragged over the view: where it would go into the text, as wt_view_json's "caret" or null, and
   the insertion point to that place once it is let go. */
char *wt_insertion_json(WtSession *session, double x, double y);
void wt_drop_at(WtSession *session, double x, double y);
/* The menu of a right click, WriteThen's own. wt_point_at, before it opens: what is selected there stays
   selected, a picture is chosen, elsewhere the insertion point goes there; 0, or on the pages 1 on a header,
   2 on a footer and 3 on a footnote, where nothing moves and wt_click with two clicks opens it.
   wt_guesses_json: at most five guesses for the word with the insertion point, ["quick",…], none if it is
   right or there are no words (wt_set_words); wt_put_guess puts one in its place. wt_original_size gives the
   chosen picture its own size again and shows all of it, or with query only tells whether that changes it.
   In today's habits (wt_set_habits) no guess is a coarse word, here and in wt_spelling_json. */
int32_t wt_point_at(WtSession *session, double x, double y);
char *wt_guesses_json(WtSession *session);
void wt_put_guess(WtSession *session, const char *guess);
bool wt_original_size(WtSession *session, int32_t query);

/* Font, Size and Style menus, on the selection or for the text typed next. wt_style items:
   0 Plain Text, 1 Bold, 2 Italic, 3 Underline, 4 Outline, 5 Shadow, 6 Condense, 7 Extend,
   8 Strike Thru, 9 Superscript, 10 Subscript, 11 None, 20-26 Underline submenu (Single, Double, Thick,
   Gray, Charcoal, Dashed, Dotted); 0, or -1 for an unknown item. */
void wt_font(WtSession *session, const char *name);
void wt_size(WtSession *session, uint16_t points);
int32_t wt_style(WtSession *session, int32_t item);
void wt_color(WtSession *session, uint16_t red, uint16_t green, uint16_t blue);

/* What the Color palette shows, of the text or, with `cells`, of the chosen cells (wt_table_fill): its
   colours, a row of eight after the other, and the present one, which need not be one of them:
   {"colors":[{"color":[0,0,0],"name":"Black"},…],"now":{"color":[0,0,0],"name":"Black"}}. Free
   with wt_string_free. */
char *wt_palette_json(WtSession *session, bool cells);

/* What the menus' check marks and the ruler show: {"font":"Geneva","size":12,"style":0,
   "underline":0,"strike":false,"vertical":0,"color":[0,0,0],"ruler":{"origin":0,"width":612,
   "left":72,"first":72,"right":540,"alignment":0,"spacing":16,"fixed":false,
   "number":72,"ticks":8,"step":4.5,"tabs":[{"at":108,"kind":0},…]}}: the first selected character's format (as in
   wt_view_json's pieces) and the first selected paragraph's ruler, in points from "origin", the
   ruler's 0 in the view. alignment: 0 left, 1 justified, 2 centred, 3 right; a tab's kind: 0
   left, 1 centre, 2 right, 3 decimal. The scale has a number every `number` points, with `ticks`
   ticks from one to the next, each at the whole point below its place; what is dragged goes to the
   nearest `step`, and then to the whole point below. Free with wt_string_free.
   The other functions change the ruler of the paragraphs the selection touches. The change is
   made to the ruler shown, the first paragraph's; the others get its new value or, with `key` 1
   (Shift held), only those whose whole ruler is as the first one's change, or, with 2 (Command),
   margins and spacing change by the same amount. wt_ruler_marker drops a margin's marker (0 the
   left margin, taking the first line's along, 1 the first line, 2 the right margin) at `to`.
   wt_ruler_tab drags a tab from `from` (negative: a new one of `kind` from its well) to `to`
   (negative: off the ruler, which removes it). wt_ruler_spacing sets the spacing's points, 1 to
   127, wt_ruler_fixed its kind, each leaving the other as it is. wt_ruler_space_by is a press on
   the button for a point less (-1) or more (1); held down, WriteNow's goes on after half a second,
   five points a second: pass going_on for those, so that Undo takes them back together. */
char *wt_format_json(WtSession *session);
void wt_ruler_align(WtSession *session, uint32_t alignment, uint32_t key);
void wt_ruler_marker(WtSession *session, uint32_t marker, double to, uint32_t key);
void wt_ruler_tab(WtSession *session, double from, double to, uint32_t kind, uint32_t key);
void wt_ruler_spacing(WtSession *session, double points, uint32_t key);
void wt_ruler_space_by(WtSession *session, int32_t by, uint32_t key, bool going_on);
void wt_ruler_fixed(WtSession *session, bool fixed, uint32_t key);

/* Format > Space Between Paragraphs..., which is WriteThen's own. What there is above and below the paragraphs
   the selection touches, in points, or the style's while a paragraph style's dialog is open:
   {"above":8,"below":null,"none":false}, "none" that there is none between paragraphs of the same style, and null
   for what differs between them; free with wt_string_free. wt_set_paragraph_space gives them all another one; what is
   negative stays as it is with each. It is a change of the ruler, for Undo too. */
char *wt_paragraph_space_json(WtSession *session);
void wt_set_paragraph_space(WtSession *session, double above, double below, int32_t none);

/* The printed pages as JSON: {"paper":[w,h],"scale":100,"pages":[{"number":1,
   "rules":[{"x","y","width","height"},...],"lines":[...],"boxes":[...]}]}, lines as in wt_view_json,
   in points from the paper's top and left edges, to be printed at `scale` percent; the rules are those
   above the footnotes; free with wt_string_free. Date and time fields print the clock's time: call wt_set_clock first.
   Boxes are table cells, {"x","y","width","height","fill":[r,g,b],"rules":[...],"dotted":[...]}:
   cell by cell, fill the rectangle, then draw its lines, {"x","y","width","height"} each: the
   rules black, the dotted ones black for a point, white for a point and so on, from their
   start. */
char *wt_print_json(WtSession *session);
/* The same pages one by one, for a book, whose pages are tens of megabytes together. wt_printed_new lays them
   out, and they stay as the document was then. wt_printed_json is wt_print_json with "count" instead of
   "pages", and wt_printed_page_json one of those, from 0; NULL if there is no such page. It takes the session
   that the pages are of. */
typedef struct WtPrinted WtPrinted;
WtPrinted *wt_printed_new(WtSession *session);
char *wt_printed_json(const WtPrinted *printed);
char *wt_printed_page_json(const WtPrinted *printed, WtSession *session, uint32_t page);
void wt_printed_free(WtPrinted *printed);
/* Print Preview, for a room of `width` by `height` pixels and `count` printed pages: view 0 (one
   page), 1 (two) or 2 (many), or spreads with `facing`; first the row that `page` (from 0) is on,
   moved on by `turn` rows, as far as there are rows:
   {"pages":[{"page":0,"rect":{"x":…,"y":…,"width":…,"height":…},"label":{…} or null}],
   "blanks":[…],"row":0,"rows":3,"visible":1,"first":0}. Draw wt_print_json's pages reduced into
   the rectangles; the blanks are the empty halves of the first and last spread, "row" and
   "visible" of "rows" what a scroll bar shows. Pass "first" back as `page`. Give the string back
   with wt_string_free. wt_preview_zoomed: how far a page at full size is scrolled in a room that
   tall so that the point `at` down the page is in the middle, with 8 pixels above and below the
   page. wt_selection_page: the page the insertion point is on, which the preview opens with. */
char *wt_preview_json(WtSession *session, double width, double height, uint32_t count, int32_t view,
                      bool facing, uint32_t page, int32_t turn);
double wt_preview_zoomed(WtSession *session, double height, double at);
uint32_t wt_selection_page(WtSession *session);

/* Strings for the caller; give them back with wt_string_free. wt_view_json gives the lines,
   highlight, insertion point and pages in the page view (pages as large as the paper, one
   below the other with a 10-point grey band between them), the "decorations" (headers,
   footers and footnotes, as lines) and footnote "rules" the pages show, and how far it is
   scrolled. In the Header/Footer and Footnote views ("view" says which) the "pages" are the
   stories' white areas, the "rules" black lines and rows around them, and "bars" the headers'
   and footers' bars, from the top of the window's text area. "fills" are table cells,
   [{"rect":{…},"color":[r,g,b]}], to be filled before the rest is drawn; the cells' lines are
   among the "rules" (black) and "dotted" (a pixel wide, every other pixel black, from the
   first), and their text among the "lines". "columns" are places where, in today's habits, a line
   between two columns of a table can be taken and dragged with wt_click, wt_extend and wt_release; the
   line shows where it is among the "rules". "alert" is the message of an alert
   waiting for "Return" (OK) or "alt+period" (Cancel) through wt_key, or null. "palette" says
   whether the table palette shows (the insertion point is in a table); its tools go to
   wt_table_tool, wt_table_fill and wt_table_borders.
   "guides" are what Show Invisibles shows besides the signs in the lines, [{"kind":"edge" | "band" |
   "from" | "to","rect":{…}}], all of single black pixels: "edge" a side of the area that the printer reaches,
   as "dotted"; "band" where the header ends or the footer begins, every fourth pixel, from the first; "from"
   along the first two rows of what is kept on one page, points down, "to" along its last two, points up.
   Those go by the paper: in every 8 columns the 4th and the 6th of the outer row and the 5th of the inner one.
   All "pages" are there, but the rest only of those that the window reaches (wt_set_scroll and
   wt_set_window_height), and what may reach over from the page beside them: ask again when others
   come into the window. "selected" says whether anything is selected, there or elsewhere. */
/* Each line of wt_view_json also has "icons": the markers shown while Show Markers is on,
   [{"marker":"header" | "footer" | "footnote" | "page" | "date" | "time" | "hyphen","x":…,
   "y":…}], each 9 points square, y from the line's top; their pictures are the shell's. And
   "invisibles" while Show Invisibles is on: [{"kind":"space" | "tab" | "paragraph","x":…,
   "y":…,"width":…,"height":…}], y from the line's top too: a space's one-pixel dot, a tab's bracket open at the top (in
   50 % grey), a paragraph end's bent arrow pointing left (9 by 8). */
char *wt_undo_item(WtSession *session);
/* Whose habits the session has: WriteNow's at first, with one step to undo and to redo in turns, or, with
   `today`, those of today (docs/deviations.md, "The habits of today"): many steps to undo and to redo. It
   can be changed at any time, and changes nothing in the document, the selection or the window; of the
   steps only the last one stays. Find and Replace All differ too (wt_find).
   wt_undo takes back the step that wt_undo_item names ("Undo Typing"), as "alt+z" through wt_key does, and
   wt_redo, in today's habits only, does the one again that wt_redo_item names ("Redo Typing"). "Undo" and
   "Redo" alone, "Can't Undo" and "Can't Redo" in WriteNow's habits, are to be dimmed. In today's habits Copy is no step, and Undo of a Cut leaves on the
   clipboard what was cut. Both show what they changed, in the view it was made in. */
void wt_set_habits(WtSession *session, bool today);
void wt_undo(WtSession *session);
char *wt_redo_item(WtSession *session);
void wt_redo(WtSession *session);
/* The titles of the menu items that are dimmed as things are, ["Cut",…], in English, by WriteNow's names; their
   keys do nothing either. */
char *wt_dimmed_json(WtSession *session);
/* wt_clear: Edit ▸ Clear. wt_count_json: what Edit ▸ Count… shows, {"of","words","characters",
   "paragraphs","characters_per_word","words_per_paragraph"}, the last two as text ("4.33",
   "n/a"); "of" is what was counted: "selection" or, without one, what the view shows: "document",
   "headers" or "footnotes". */
void wt_clear(WtSession *session);
char *wt_count_json(WtSession *session);

/* The Check Spelling window (Edit ▸ Check Spelling…). wt_words_new reads a word list, UTF-8 with a
   word on each line (words/english.txt, or words/dutch.txt, which says itself that it is Dutch: then
   compounds of its words are right too, and the guesses go by Dutch spelling); sessions share it and
   keep it after wt_words_free. What was learned stays when a session gets another list.
   wt_words_count: how many words a text of the user's has as such a list, to go after the others;
   0 if it is something else.
   wt_spelling: 0 opens the window, 1 is Check, 2 Ignore, 3 Learn, 4 Forget, 5 its check box Check
   after replace, 6 closes it, 7 looks up again what is selected, after a change of the words. In
   today's habits (wt_set_habits) 0 begins with Check, but where one word is selected. "began" says so
   until something else is done: what is typed meanwhile comes where the insertion point was, a key
   that deletes only goes back there, and so does 6. wt_use_guess: a guess's button, from 0.
   wt_spelling_json: {"open","next","began","check_after_replace",
   "guesses":["quick",…],"dimmed","message"}; "dimmed" is how many of the guesses are, from the first,
   and the message stands in their place. The word is the selection. "next": nothing was done in the
   text since. 0 goes on checking, as 1 does, the menu item is Check Next, and in today's habits
   Return is Check, which is for the shell to do.
   wt_learned_words: what Learn and Forget have done, a word on each line, for the shell to keep
   and give to its other documents with wt_set_learned_words. */
typedef struct WtWords WtWords;
WtWords *wt_words_new(const char *list);
size_t wt_words_count(const char *list);
void wt_words_free(WtWords *words);
/* wt_set_words takes a list in the place of all there were, wt_add_words puts one for another language beside it: then
   each paragraph goes by the list that knows more of its words, where they do not tell by that of the paragraph before,
   and at the start of a document by the first. wt_in_another_language: 1 if the paragraph with the insertion point, or
   one anywhere, is in none of the languages of the lists, so that another may help. */
void wt_set_words(WtSession *session, const WtWords *words);
void wt_add_words(WtSession *session, const WtWords *words);
int32_t wt_in_another_language(WtSession *session, bool anywhere);
void wt_spelling(WtSession *session, int32_t action);
void wt_use_guess(WtSession *session, uint32_t index);
char *wt_spelling_json(WtSession *session);
char *wt_learned_words(WtSession *session);
void wt_set_learned_words(WtSession *session, const char *words);

char *wt_view_json(WtSession *session);

/* For a screen reader, which finds nothing in a drawing: {"text","start","end","backward","place"}.
   "text" is the page with the insertion point, or the header, note or cell it is in, a line of it for
   each line in the window; a picture or a footnote's reference has its name there, in square brackets.
   "start" and "end" are the selection, in UTF-16 units, and "backward" whether its first end moves.
   "place" is where that is: "Page 2", "Footnote 1", "Table, row 1, column 3"; it is said when it
   changes. wt_read_at selects a part of the same text. wt_read_rect_json says where a part of it shows,
   as wt_view_json has its "caret", or as much of it as its first line has, and null if it does not;
   wt_read_point the place in it of the character at a point of the view, -1 where none of it is. wt_type_over
   types in the place of a part, for an input method: the accent that is chosen for a letter that is there
   already, or what dictation takes for another word. Behind that letter it is one step for Undo with it. With an empty text the part only goes, for what is
   being composed instead of it.
   wt_set_reads says how much text that is. "on" is for when somebody listens: reading aloud ends where the
   text does, so it has some twenty pages then, and not only the one with the insertion point. "joined" leaves out the break at the end
   of a line that goes on in the next, where a voice would stop; "lines" tells where each line begins then. It is
   true of all of these from then on, so ask for the text again. */
char *wt_reading_json(WtSession *session);
void wt_set_reads(WtSession *session, bool on, bool joined);
void wt_read_at(WtSession *session, uint32_t start, uint32_t end, bool backward);
char *wt_read_rect_json(WtSession *session, uint32_t start, uint32_t end);
int32_t wt_read_point(WtSession *session, double x, double y);
void wt_type_over(WtSession *session, uint32_t start, uint32_t end, const char *text);

/* wt_set_window_height: how tall the window shows the document, in points, and how much of that is
   "above" the first page while it is scrolled to the start (0: nothing), which it then also has below
   the last; wt_set_scroll: how far down it is scrolled, less than 0 where only some of that shows.
   Headers, footers and notes are laid out only for the pages in view, so ask for the view again when
   other pages come into it. The core scrolls too (the Home key, another view): the view's "scroll"
   then differs from what was set. */
/* View ▸ Show Markers / Hide Markers (and wt_invisibles: Show Invisibles): toggles (query 0)
   or only tells (query nonzero) whether markers show. wt_set_clock gives the local date and time for Insert Date/Time… (month 1-12,
   hour 0-23). wt_insert: Format ▸ Insert Page # (0), Insert Soft Hyphen (1), Page Break (2),
   Column Break (3), Insert Date/Time… (4, opening its dialog). wt_date_time acts in that
   dialog (0 nothing, 1 Date, 2 Time, 3 Fixed Text, 4 Updating Marker, 5 OK, 6 Cancel) and
   returns its state: bit 1 open, 2 Time, 4 Updating Marker. A marker has one form: wt_date_text says
   what it shows now, the date or with time not 0 the time. wt_insert_dated puts in another form, as text. */
bool wt_markers(WtSession *session, int32_t query);
bool wt_invisibles(WtSession *session, int32_t query);
void wt_set_window_height(WtSession *session, double height, double above);
void wt_set_scroll(WtSession *session, double y);
void wt_set_clock(WtSession *session, uint16_t year, uint8_t month, uint8_t day, uint8_t hour,
                  uint8_t minute);
void wt_insert(WtSession *session, int32_t what);

/* Justified lines. In wt_view_json's and wt_print_json's lines each word of one is a piece of its own,
   with the space after it and "width": how wide the two are together, for an underline.

   Words. Where a piece's text is not laid out as wide as it is drawn, the piece has
   "words":[[from,x,spread],…]: a word that starts at UTF-16 unit "from" of "text" is drawn "x" points
   right of the piece's start, each of its characters "spread" points further from the next (closer, if it
   is negative). It goes on to the next one's "from". A fourth number, "wide", is how many times as wide as
   the font has them its characters are drawn, before "spread": bold ones, up to 1.08.

   Pictures. A piece in wt_view_json's and wt_print_json's lines that is a picture has an empty
   "text" and "graphic":{"id":1,"frame":[top,left,bottom,right],"picture":[…]}: rectangles in
   points from where the picture stands, the piece's x on the baseline (raised by "vertical").
   Draw the picture into "picture", as much of it as lies in "frame" (and in the line). An id stays the
   same picture's. wt_picture_json gives what it is made of, or null for one WriteThen cannot draw:
   {"width":w,"height":h,"density":d,"layers":[…]}, where all is in points of the picture as it was made,
   and the layers are to be drawn over each other as they come, each one of these:
     {"paint":[left,top,width,height]}: pixels, which wt_picture_pixels gives by the layer's number from 0
       (RGBA, rows from the top; 4 × width × height bytes for wt_bytes_free), once after each
       wt_picture_json. There is one for each point, or more if it is a photograph that has more;
     {"invert":[…]}: the same, but where they are not clear what is below becomes its opposite, as with the
       blend mode "difference";
     {"text":{"x":…,"y":…,"across":…,"down":…,"inverts":false,"clip":null,"pieces":[…]}}: pieces as those of a
       line, their "x" from the text's, on the baseline "y"; the text is stretched from there, "across" and
       "down" times. With "inverts" it is white and drawn as "invert". "clip" is null or the [top,left,bottom,
       right] outside which nothing of it shows.
   "density" is how many pixels a point needs for all that is in it to show, 1 or more.
   wt_pictures_json gives the pictures on the session's clipboard (of 0) or in the document (1):
   {"ids":[…],"alone":null}, where "alone" is a "graphic" as above if one is all that is on the clipboard.
   wt_picture_png takes the PNG file the shell made of a whole picture; what wt_clipboard_text and
   wt_export give as RTF after that, and wt_save_docx, has it beside the QuickDraw picture, for programs of today.
   wt_graphics_hidden: View ▸ Hide Graphics, toggles (query 0) or only tells whether the shell is to
   draw a grey box in each picture's place. "chosen" in the view is null or a picture chosen with
   a double click: {"frame":{…},"handles":[{"kind":"right" | "bottom" | "corner","rect":{…}}]}, a
   frame of dotted lines just inside its rectangle and the handles in it; presses and drags on
   them go through wt_click, wt_extend and wt_release as others do. During a drag it is the
   frame the picture will get, without handles.
   wt_insert_pict: File ▸ Insert Document/Graphic… with a PICT file; wt_insert_image with an image
   of width by height pixels, to show at across by down points, or smaller if a page has no room for
   that; wt_insert_document with a WriteNow 4 document. All 0, or -1 if they cannot.
   wt_insert_text: with a text file (see wt_session_open_text).
   wt_insert_line: Format ▸ Insert Horizontal Line… with the dialog's choices, line 0-23 and fill
   0-20; returns them as line + 256 × fill for the next time, and with a negative line only tells.
   wt_line_image: how such a line looks, for the dialog. */
char *wt_picture_json(WtSession *session, size_t id);
uint8_t *wt_picture_pixels(WtSession *session, size_t id, size_t layer, uint32_t *width, uint32_t *height);
char *wt_pictures_json(WtSession *session, int32_t of);
void wt_picture_png(WtSession *session, size_t id, const uint8_t *data, size_t len);
bool wt_graphics_hidden(WtSession *session, int32_t query);
int32_t wt_insert_pict(WtSession *session, const uint8_t *data, size_t len);
int32_t wt_insert_image(WtSession *session, const uint8_t *rgba, uint32_t width, uint32_t height,
                        uint16_t across, uint16_t down);
int32_t wt_insert_document(WtSession *session, const uint8_t *data, size_t len);
void wt_insert_text(WtSession *session, const char *text, int32_t line_breaks);
int32_t wt_insert_line(WtSession *session, int32_t line, int32_t fill);
uint8_t *wt_line_image(uint8_t line, uint8_t fill, uint16_t across, uint32_t *width, uint32_t *height);

/* View ▸ Clean Up Windows…, which is about no document: where the documents' windows go in an arrangement,
   0 each title above the next one's, 1 on one place, 2 above each other, 3 beside each other, 4 as small
   as they go, in rows (spec/screen.md, CW1). For count windows as wide as widths say or as wide as there
   is room, the front one first, on a screen with room for windows of this size, the smallest a window
   gets, and how high its title is: [{"x":…,"y":…,"width":…,"height":…},…], y down (wt_string_free). */
typedef struct {
    double width, height, smallest_width, smallest_height, title;
} WtScreen;
char *wt_arrangement_json(uint32_t arrangement, const double *widths, size_t count, const WtScreen *screen);

uint32_t wt_date_time(WtSession *session, int32_t action);
char *wt_date_text(WtSession *session, int32_t time);
void wt_insert_dated(WtSession *session, const char *text);

/* The Find/Replace window (Edit ▸ Find/Replace…). wt_find sets its fields and check boxes and does
   what a button does: find and replace are the fields' texts, null to leave one as it was; options
   has 1 for Find Backward, 2 for Wrap Around, 4 for Whole Word and 8 for Match Case, or is negative
   to leave them; action 0 nothing, 1 Find (and Edit ▸ Find Again, which with an empty Find text
   opens the window instead), 2 Replace, 3 Replace, then Find,
   4 Replace All. What there is to say ("Text not found.") comes as the view's "alert".
   In today's habits (wt_set_habits) Find goes round all of the document whatever Wrap Around says, and
   changes the view where it has to; Replace All goes through all of it too, or only through a selection
   of more than a word, and then the alert says "in the selection".
   wt_find_json: {"find":"…","replace":"…","options":0}. */
void wt_find(WtSession *session, const char *find, const char *replace, int32_t options, int32_t action);
char *wt_find_json(WtSession *session);

/* Edit ▸ Change Case… for the selected text: 0 Capitalize Words, 1 Lowercase, 2 Uppercase (the
   dialog's default button). */
void wt_change_case(WtSession *session, int32_t choice);

/* File ▸ WriteNow Preferences…, the settings the core knows: quotation marks typed as they are
   instead of curly, a ruler in centimetres instead of inches, and whether the text of a style loses
   what was changed in it by hand when the style is edited. The shell keeps them and tells every
   session. */
void wt_set_preferences(WtSession *session, bool straight_quotes, bool centimetres, bool drop_changes);

/* View > Go to Page...: scrolls to the top of the page with that number, as pages are numbered on
   paper. With 0 it stays and gives the number the dialog proposes, that of the next page. */
uint32_t wt_go_to_page(WtSession *session, uint32_t page);

/* Print Preview's third tool: scrolls to the top of a page, counted from 0, whatever its number. */
void wt_show_page(WtSession *session, uint32_t page);

/* View > Go to Selection: scrolls to the insertion point or the start of the selection. */
void wt_go_to_selection(WtSession *session);

/* File ▸ Page Setup… Lengths are in points; the four from auto_notes to fractional are 0 or 1. */
typedef struct {
    double paper_width, paper_height;   /* as the paper lies: wider than high for landscape */
    double header, footer;              /* heights; they only change while fixed_bands is 1 */
    double binding_left, binding_right;
    double wrap;                        /* Page Wrap Factor, 6 to 64 */
    uint32_t scale;                     /* Reduce or Enlarge, percent */
    uint32_t columns, first_page, first_note;
    uint32_t auto_notes;                /* Auto-Number Footnotes */
    uint32_t fixed_bands;               /* Set Header/Footer Height */
    uint32_t alternate;                 /* the binding margins' Alternate */
    uint32_t fractional;                /* Fractional Widths */
    uint32_t ruler;                     /* Ruler Reduction, percent, 25 to 400; another one takes
                                           all rulers along */
} WtPageSetup;
void wt_page_setup(WtSession *session, WtPageSetup *setup);
/* OK in the dialog: 0, or -1 if a setting cannot be; nothing changes then. A changed wrap factor
   needs the question "Are you sure you want to change the page wrap factor?" first (the shell asks
   it); a narrower column brings the view's "alert". */
int32_t wt_set_page_setup(WtSession *session, const WtPageSetup *setup);

/* Tables. wt_insert_table: Format ▸ Insert Table with the dialog's choices (format 1-8, the
   dialog's pictures row by row; columns; rows); a table too tall for a page brings the view's
   "alert" instead. wt_table_item: the Format menu's item, 0 none, 1 Insert Table, 2 Text to Table
   (text is selected), 3 Table to Text (in a table); wt_text_to_table and wt_table_to_text run the
   last two. wt_table_tool: the palette's tools 1-7 from the top (add columns, add rows,
   remove columns, remove rows, cut cells into rows, into columns, join the chosen cells);
   returns 1 for what WriteThen does not do yet, else 0. wt_table_fill: tool 8, a colour for the chosen
   cells. wt_table_borders: tool 9, the Borders dialog's OK with six line styles, for the top,
   right, bottom and left edges and, with several cells chosen, the level and the upright lines
   inside: -1 to leave a line, 0 none, 225 a hairline, 1 a line, 3 thick, 5 double, 17 dotted.
   wt_table_border: the style that line 0 to 5 of them has now, -1 where the cells differ.
   wt_chosen_cells: how many cells are chosen, 0 outside a table. Clicks in cells (wt_click)
   and drags across them (wt_extend) choose cells; Tab and shift+Tab (wt_key) move between
   them. wt_can_join: 1 if tool 7 works, with several cells chosen that no other lies between. */
void wt_insert_table(WtSession *session, uint8_t format, uint32_t columns, uint32_t rows);
int32_t wt_table_item(WtSession *session);
void wt_text_to_table(WtSession *session, uint8_t format);
void wt_table_to_text(WtSession *session);
int32_t wt_table_tool(WtSession *session, int32_t tool);
void wt_table_fill(WtSession *session, uint16_t red, uint16_t green, uint16_t blue);
void wt_table_borders(WtSession *session, const int32_t styles[6]);
int32_t wt_table_border(WtSession *session, uint32_t line);
size_t wt_chosen_cells(WtSession *session);
int32_t wt_can_join(WtSession *session);
void wt_string_free(char *s);

/* The document as WriteNow 4 bytes, or as WriteNow 2.2 or MacWrite ones, which keep less (NULL if it
   is too long for those), or as Word's .docx (docs/docx.md); give them back with wt_bytes_free. wt_changed: whether the document is
   another than when it was made, opened or last given to wt_saved; it is not when Undo or Redo has
   brought back what it was then. One made of a file of another kind (an older one, MacWrite, RTF, Word) has
   yet to be saved: in WriteNow's habits (wt_set_habits) it counts as changed until then.
   wt_default_document: the WriteNow 4 bytes with the place of the selection, for File > Save As
   Default Document; the shell keeps them and gives them to wt_session_new_from for every new
   document.
   wt_copy_said: what to tell the user about the last copy of wt_save_older, wt_save_macwrite or
   wt_save_docx, once it is saved: what the format does not have of the document, or, if there is no copy, why; NULL if
   there is nothing to tell. */
uint8_t *wt_save(WtSession *session, size_t *len);
uint8_t *wt_save_older(WtSession *session, size_t *len);
uint8_t *wt_save_macwrite(WtSession *session, size_t *len);
uint8_t *wt_save_docx(WtSession *session, size_t *len);
char *wt_copy_said(WtSession *session);
/* Before what wt_save_docx gave last becomes the document's own file: what would be lost by it, as a list in a
   sentence ("2 comments and highlighting"), to ask about; NULL if there is nothing (wt_string_free). With replaces it
   takes the place of the file that the document was opened from, and what WriteThen left out of that counts too.
   wt_docx_agreed: the user agrees to all that wt_docx_lost tells with the same replaces, and is not asked about it again as long as the document is saved
   as .docx. wt_saved_docx is wt_saved once such a file is written. */
char *wt_docx_lost(WtSession *session, bool replaces);
void wt_docx_agreed(WtSession *session, bool replaces);
void wt_saved_docx(WtSession *session);
uint8_t *wt_default_document(WtSession *session, size_t *len);
bool wt_changed(WtSession *session);
void wt_saved(WtSession *session);
/* Where the user may type on while the file is written: tells that the document goes to it as it is now. The next
   wt_saved or wt_saved_docx is about that, and what was changed since is not saved. With goes false it was not written. */
void wt_saving(WtSession *session, bool goes);
/* File ▸ Revert to Saved (1), for one never saved to what it began as (in today's habits there is nothing
   to go back to then), or, for a document without changes, Revert to Backup (2), the document as it was
   saved the time before: wt_revert_item tells which it is now, 0 for neither, and wt_revert does it, as
   one step that Undo takes back. After Revert to Backup the document is a changed one. A WriteNow file
   holds its own backup; wt_save writes none. */
int32_t wt_revert_item(WtSession *session);
void wt_revert(WtSession *session);
/* The copy a shell keeps of a changed document, to bring it back after a crash or a power cut. wt_copy
   gives what wt_save does (wt_bytes_free), or NULL while the document is as it was the last time.
   wt_brought_back tells of a session just opened from such a copy: it counts as changed. file is what
   the file has that it was saved in, for Revert to Saved, or NULL: it has never been saved. wt_rich_brought_back
   is the same for one that was in a .docx, which wt_rich_new has read. The copy knows what was left out of that
   file, and what else is in it of a Word document. */
uint8_t *wt_copy(WtSession *session, size_t *len);
/* The same in two parts, so that nobody who types waits for a book: wt_copy_new is short, and gives the document as
   it is then, or NULL as wt_copy does. wt_copy_bytes makes the bytes of it, on any thread. */
typedef struct WtCopy WtCopy;
WtCopy *wt_copy_new(WtSession *session);
uint8_t *wt_copy_bytes(const WtCopy *copy, size_t *len);
void wt_copy_free(WtCopy *copy);
void wt_brought_back(WtSession *session, const uint8_t *file, size_t len);
void wt_rich_brought_back(WtRichText *rich, WtSession *session);

/* The document in another format (wt_string_free), in UTF-8: kind 0 text, 1 text with a line feed
   after each line, 2 RTF. WriteNow saves these as copies: the document keeps its name and stays
   as changed as it was. */
char *wt_export(WtSession *session, int32_t kind);

/* File ▸ Merge… (spec/merge.md): merges the letter in a session with the records from to to of the
   data document it names, counted from 1 (-1: none given); NULL if to comes before from, as
   WriteNow does nothing then. wt_merge_step goes on until something is needed (wt_string_free):
   {"kind":"document","name":"…","data":true} the document a DATA command names, or with false an
   INCLUDE command, to give with wt_merge_document (bytes of a WriteNow, MacWrite or Word
   document or of an RTF file, false if they are none; NULL: not found) or wt_merge_text (see
   wt_session_open_text); {"kind":"ask","message":"…","before":"…"} an answer, shown the one
   before it, to give with wt_merge_answer; {"kind":"problem","message":"…"} tells of an error in
   the letter: WriteNow asks whether to stop or continue; {"kind":"done"}. wt_merge_finish frees
   the merge and gives the letters made as a new document, also of a merge that was stopped;
   wt_merge_free only frees it.
   For the Merge Helper: wt_insert_merge_text puts a command or a field name in the place of
   the selection, wt_insert_data_command «DATA name» in the place of the text's DATA command or at
   its start (with NULL, when no document was chosen, only the insertion point goes there);
   wt_data_command gives the name in that command (wt_string_free), or NULL;
   wt_field_names and wt_field_names_text give the field names of a data document, as a JSON list,
   NULL if it cannot be read. */
typedef struct WtMerge WtMerge;
WtMerge *wt_merge_new(WtSession *letter, int32_t from, int32_t to, WtMetrics metrics);
char *wt_merge_step(WtMerge *merge);
bool wt_merge_document(WtMerge *merge, const uint8_t *data, size_t len);
void wt_merge_text(WtMerge *merge, const char *text, int32_t line_breaks);
void wt_merge_answer(WtMerge *merge, const char *answer);
WtSession *wt_merge_finish(WtMerge *merge);
void wt_merge_free(WtMerge *merge);
void wt_insert_merge_text(WtSession *session, const char *text);
char *wt_data_command(WtSession *session);
void wt_insert_data_command(WtSession *session, const char *name);
char *wt_field_names(const uint8_t *data, size_t len);
char *wt_field_names_text(const char *text, int32_t line_breaks);

/* The system's clipboard. Sessions cut, copy and paste by themselves (wt_key "alt+x", "alt+c" and
   "alt+v"). After a cut or a copy the shell puts on the system's clipboard what wt_clipboard_text
   (kind 0 text, 1 RTF; wt_string_free) and wt_clipboard (for other documents of WriteThen;
   wt_bytes_free) give; null if nothing was copied. On the Mac also wt_clipboard_rtfd_json, null if no
   picture in it has a PNG file (wt_picture_png): {"rtf":"…","files":[…]}, the text of an RTFD package and a
   "graphic" for each picture in it, the first of which is to lie beside the text as "Picture 1.png". Before a paste, if the system's clipboard has
   changed since, it gives the session what is there with wt_set_clipboard (false: not from
   WriteThen) or wt_set_clipboard_text. wt_clipboard_session gives what a paste would put in as a
   document of its own, for Edit > Show Clipboard (null: nothing; wt_session_free). */
char *wt_clipboard_text(WtSession *session, int32_t kind);
char *wt_clipboard_rtfd_json(WtSession *session);
uint8_t *wt_clipboard(WtSession *session, size_t *len);
bool wt_set_clipboard(WtSession *session, const uint8_t *data, size_t len);
void wt_set_clipboard_text(WtSession *session, const char *text);
WtSession *wt_clipboard_session(WtSession *session, WtMetrics metrics);
void wt_bytes_free(uint8_t *bytes, size_t len);

#ifdef __cplusplus
}
#endif

#endif
