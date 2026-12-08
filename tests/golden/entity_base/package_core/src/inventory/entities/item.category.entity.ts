import { Entity } from 'typeorm';
import { BusinessScopedEntity } from '@lumivyatechnology/nest-core';

@Entity('item_categories')
export class ItemCategoryEntity extends BusinessScopedEntity {}
 
