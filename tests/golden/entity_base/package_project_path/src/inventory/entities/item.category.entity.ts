import { Entity } from 'typeorm';
import { BusinessScopedEntity } from '../../business/libraries/business.scoped';

@Entity('item_categories')
export class ItemCategoryEntity extends BusinessScopedEntity {}
 
