export interface Collection {
  id: number;
  name: string;
  description?: string | null;
  item_count: number;
  /** For the post that the list was asked about. */
  has_post: boolean;
}

export interface CollectionList {
  data: Collection[];
  /** Every saved post, in a collection or not. */
  saved_count: number;
}

export interface CollectionInput {
  name: string;
  description?: string;
}

export const MAX_COLLECTIONS = 50;

export const MAX_COLLECTION_NAME = 50;

export const PATH = '/api/bookmark-collections';
